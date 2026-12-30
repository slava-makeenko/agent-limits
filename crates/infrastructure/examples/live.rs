//! Reads real limits through the installed CLIs: `cargo run -p limits-infrastructure --example live`.
//! Prints numbers only (no emails). Spends no tokens.

use std::sync::Arc;
use std::time::Instant;

use limits_application::ports::{AccountDiscovery, UsageReader};
use limits_domain::{Account, AccountId, ProviderKind};
use limits_infrastructure::{AntigravityReader, ClaudeReader, CliDiscovery, CodexReader, Toolbox};

#[tokio::main]
async fn main() {
    let started = Instant::now();
    let tools = Arc::new(Toolbox::detect());
    println!("toolbox ready in {:?}", started.elapsed());
    let codex = Arc::new(CodexReader::new(tools.clone()));
    let claude = Arc::new(ClaudeReader::new(tools.clone()));
    let agy = Arc::new(AntigravityReader::new(tools.clone()));

    let discovery = CliDiscovery::new(tools.clone(), codex.clone(), claude.clone(), agy.clone());
    let started = Instant::now();
    let found = discovery.discover().await;
    println!("discovery in {:?}", started.elapsed());
    for p in &found.providers {
        println!("  {:?} installed={} path={:?}", p.kind, p.installed, p.path);
    }
    for a in &found.accounts {
        println!(
            "  {:?} home={:?} signed_in={} email={} label={:?}",
            a.kind,
            a.home,
            a.signed_in,
            a.email.is_some(),
            a.suggested_label
        );
    }

    for (n, found) in found.accounts.iter().enumerate() {
        let account = Account::new(
            AccountId::new(format!("a{n}")).unwrap(),
            found.kind,
            found.home.clone(),
        );
        let reader: &dyn UsageReader = match found.kind {
            ProviderKind::Codex => codex.as_ref(),
            ProviderKind::Claude => claude.as_ref(),
            ProviderKind::Antigravity => agy.as_ref(),
        };
        let started = Instant::now();
        let result = reader.read(&account, true).await;
        match result {
            Ok(s) => {
                println!(
                    "{:?} {:?} in {:?}: source={:?} identity={}",
                    found.kind,
                    found.home,
                    started.elapsed(),
                    s.source,
                    s.identity.is_some()
                );
                for w in &s.windows {
                    println!(
                        "    {:?} {} min used {:.1}% resets {:?}",
                        w.group,
                        w.minutes,
                        w.used_percent,
                        w.resets_at.map(|t| t.as_millis())
                    );
                }
            }
            Err(e) => println!(
                "{:?} {:?} in {:?}: error {e:?}",
                found.kind,
                found.home,
                started.elapsed()
            ),
        }
    }
}
