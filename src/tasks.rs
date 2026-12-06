use std::{fmt::Write, path::Path, time::Duration};

use cln_plugin::Plugin;
use cln_rpc::{
    ClnRpc,
    model::requests::{ListinvoicesRequest, WaitanyinvoiceRequest},
};
use nostr::{
    event::{Event, EventBuilder, FinalizeEventAsync, Kind, Tag},
    nips::nip57::Nip57Tag,
};
use nostr_sdk::{authenticator::SignerAuthenticator, client::Client};
use tokio::fs;

use crate::{CLNADDRESS_PAYINDEX_FILENAME, structs::PluginState};

pub async fn zap_receipt_sender(plugin: Plugin<PluginState>) -> Result<(), anyhow::Error> {
    let mut rpc = ClnRpc::new(&plugin.state().rpc_path).await?;
    let keys = plugin.state().nostr_zapper_keys.clone().unwrap();
    let mut lastpay_index = match plugin.state().payindex {
        Some(idx) => idx,
        None => {
            let invoices = rpc
                .call_typed(&ListinvoicesRequest {
                    label: None,
                    invstring: None,
                    payment_hash: None,
                    offer_id: None,
                    index: None,
                    start: None,
                    limit: None,
                })
                .await?;
            let current_max = invoices
                .invoices
                .iter()
                .filter_map(|inv| inv.pay_index)
                .max()
                .unwrap_or(0);
            save_payindex(&plugin.state().plugin_dir, current_max).await?;
            current_max
        }
    };
    let mut backoff = Duration::from_secs(1);
    log::debug!("lastpay_index: {lastpay_index}");
    loop {
        match rpc
            .call_typed(&WaitanyinvoiceRequest {
                lastpay_index: Some(lastpay_index),
                timeout: None,
            })
            .await
        {
            Ok(o) => {
                backoff = Duration::from_secs(1);
                log::debug!("{o:?}");
                lastpay_index = o.pay_index.unwrap_or(lastpay_index + 1);
                save_payindex(&plugin.state().plugin_dir, lastpay_index).await?;
                if let Some(desc) = o.description {
                    if let Ok(zap_request) = Event::from_json(desc.as_bytes()) {
                        if zap_request.kind != Kind::ZapRequest || zap_request.verify().is_err() {
                            continue;
                        }
                        let Some(bolt11) = o.bolt11 else {
                            log::warn!("No bolt11 found for zap receipt!");
                            continue;
                        };
                        let Some(preimage) = o.payment_preimage else {
                            log::warn!("No preimage found for zap receipt!");
                            continue;
                        };
                        let preimage_hex = bytes_to_hex(&<[u8; 32]>::from(preimage));
                        let mut tags: Vec<Tag> = vec![
                            Nip57Tag::Bolt11(bolt11).into(),
                            Nip57Tag::Description(desc).into(),
                            Nip57Tag::Preimage(preimage_hex).into(),
                        ];
                        for kind in ["e", "a", "p"] {
                            if let Some(tag) =
                                zap_request.tags.iter().find(|tag| tag.kind() == kind)
                            {
                                tags.push(tag.clone());
                            }
                        }
                        tags.push(Nip57Tag::Sender(zap_request.pubkey).into());

                        let zap_receipt = match EventBuilder::new(Kind::ZapReceipt, "")
                            .tags(tags)
                            .finalize_async(&keys)
                            .await
                        {
                            Ok(o) => o,
                            Err(e) => {
                                log::warn!("Could not sign zap receipt:{e}");
                                continue;
                            }
                        };
                        if let Ok(zap_receipt_json) = zap_receipt.try_as_json() {
                            log::debug!("{zap_receipt_json}");
                        }

                        let client = Client::builder()
                            .authenticator(SignerAuthenticator::new(keys.clone()))
                            .build();

                        let mut added_relays = 0usize;
                        for tag in zap_request.tags.as_slice() {
                            if tag.kind() == "relays" {
                                for raw_url in tag.as_slice().iter().skip(1) {
                                    if added_relays >= 10 {
                                        break;
                                    }
                                    match nostr::types::RelayUrl::parse(raw_url) {
                                        Ok(relay_url) => match client.add_relay(&relay_url).await {
                                            Ok(_) => added_relays += 1,
                                            Err(e) => log::warn!(
                                                "Could not add relay {relay_url} to client: {e}"
                                            ),
                                        },
                                        Err(e) => log::warn!(
                                            "Ignoring invalid relay URL `{raw_url}` in zap request: {e}"
                                        ),
                                    }
                                }
                            }
                        }
                        if client.relays().await.is_empty() {
                            log::warn!("No relays included in zap request!");
                            continue;
                        }
                        tokio::task::spawn(async move {
                            client.connect().and_wait(Duration::from_secs(10)).await;
                            match client.send_event(&zap_receipt).await {
                                Ok(o) => {
                                    for (url, failure) in o.failed {
                                        log::warn!("Sending to relay {url} failed: {failure}");
                                    }
                                    for (url, _success) in o.success {
                                        log::info!("Successfully sent zap_receipt to relay: {url}");
                                    }
                                }
                                Err(e) => log::warn!("Could not send zap receipt: {e}"),
                            }
                        });
                    }
                }
            }
            Err(e) => {
                log::warn!("Err waiting on invoices: {e}");
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(Duration::from_secs(30));
                match ClnRpc::new(&plugin.state().rpc_path).await {
                    Ok(new_rpc) => rpc = new_rpc,
                    Err(reconnect_err) => {
                        log::warn!("Failed to reconnect to CLN RPC: {reconnect_err}");
                    }
                }
            }
        }
    }
}

pub async fn save_payindex(path: &Path, payindex: u64) -> Result<(), anyhow::Error> {
    let serialized = serde_json::to_string(&payindex)?;
    fs::write(
        path.join(format!("{CLNADDRESS_PAYINDEX_FILENAME}.tmp")),
        serialized,
    )
    .await?;
    fs::rename(
        path.join(format!("{CLNADDRESS_PAYINDEX_FILENAME}.tmp")),
        path.join(CLNADDRESS_PAYINDEX_FILENAME),
    )
    .await?;
    Ok(())
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}
