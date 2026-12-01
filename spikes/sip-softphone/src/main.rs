//! Throwaway spike: can `rvoip-sip` `Endpoint` drive a local audio SIP call
//! that maps cleanly onto xbabel's `CallProvider` (place / answer / mute / hangup)?
//!
//! Not production. Not a workspace member.

use std::time::Duration;

use rvoip_sip::{Config, Endpoint, EndpointProfile};

#[tokio::main]
async fn main() -> rvoip_sip::Result<()> {
    println!("=== xbabel spike: sip-softphone ===");
    println!("question: Endpoint local call → CallProvider shape?");
    println!();

    let bob_task = tokio::spawn(async {
        let mut bob = Endpoint::builder()
            .name("bob")
            .profile(EndpointProfile::Custom(Config::local("bob", 15071)))
            .build()
            .await?;
        println!("[bob] listening on udp/15071");
        println!("[bob] state=Idle");

        let incoming = bob.wait_for_incoming().await?;
        println!("[bob] state=RingingIncoming from={}", incoming.from());
        let call = incoming.answer().await?;
        println!("[bob] state=Connected id={}", call.id());

        call.wait_for_end(None).await?;
        println!("[bob] state=Ended");
        bob.shutdown().await
    });

    tokio::time::sleep(Duration::from_millis(400)).await;

    let alice = Endpoint::builder()
        .name("alice")
        .profile(EndpointProfile::Custom(Config::local("alice", 15070)))
        .build()
        .await?;
    println!("[alice] bound udp/15070");
    println!("[alice] state=Dialing → sip:bob@127.0.0.1:15071");

    let call = alice
        .call_and_wait("sip:bob@127.0.0.1:15071", Some(Duration::from_secs(10)))
        .await?;
    println!("[alice] state=Connected id={}", call.id());

    // Softphone minimum controls used by CallProvider.
    call.mute().await?;
    println!("[alice] mute() ok (maps to CallProvider::set_muted(true))");
    tokio::time::sleep(Duration::from_millis(250)).await;
    call.hangup_and_wait(Some(Duration::from_secs(5))).await?;
    println!("[alice] state=Ended (hangup)");
    alice.shutdown().await?;

    bob_task
        .await
        .map_err(|err| rvoip_sip::SessionError::Other(err.to_string()))??;

    println!();
    println!("verdict: YES — local UDP Endpoint call works; place/answer/mute/hangup exist.");
    println!("next: registered UDP Asterisk/FreeSWITCH profile + OS audio in xbabel-sip.");
    Ok(())
}
