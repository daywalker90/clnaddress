use std::{fmt::Write, path::Path, time::Duration};

use cln_plugin::Plugin;
use cln_rpc::{ClnRpc, model::requests::WaitanyinvoiceRequest};
use nostr::{
    event::{Event, FinalizeEventAsync},
    nips::nip57::{self, Nip57Tag},
};
use nostr_sdk::{authenticator::SignerAuthenticator, client::Client};
use tokio::fs;

use crate::{CLNADDRESS_PAYINDEX_FILENAME, structs::PluginState};

pub async fn zap_receipt_sender(plugin: Plugin<PluginState>) -> Result<(), anyhow::Error> {
    let mut rpc = ClnRpc::new(&plugin.state().rpc_path).await?;
    let keys = plugin.state().nostr_zapper_keys.clone().unwrap();
    let mut lastpay_index = plugin.state().payindex;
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
                log::debug!("{o:?}");
                lastpay_index = o.pay_index.unwrap_or(lastpay_index + 1);
                save_payindex(&plugin.state().plugin_dir, lastpay_index).await?;
                if let Some(desc) = o.description {
                    if let Ok(zap_request) = Event::from_json(desc.as_bytes()) {
                        let Some(bolt11) = o.bolt11 else {
                            log::warn!("No bolt11 found for zap receipt!");
                            continue;
                        };
                        let Some(preimage) = o.payment_preimage else {
                            log::warn!("No preimage found for zap receipt!");
                            continue;
                        };
                        let preimage_hex = bytes_to_hex(&<[u8; 32]>::from(preimage));
                        let zap_receipt =
                            nip57::ZapReceipt::new(bolt11, &zap_request).preimage(preimage_hex);

                        let zap_receipt = match zap_receipt.finalize_async(&keys).await {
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

                        for tag in zap_request.tags {
                            if let Ok(Nip57Tag::Relays(relay_urls)) = Nip57Tag::parse(tag) {
                                for relay_url in relay_urls.iter().take(10) {
                                    if let Err(e) = client.add_relay(relay_url).await {
                                        log::warn!(
                                            "Could not add relay {relay_url} to client: {e}"
                                        );
                                    }
                                }
                            }
                        }
                        if client.relays().await.is_empty() {
                            log::warn!("No relays included in zap request!");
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
