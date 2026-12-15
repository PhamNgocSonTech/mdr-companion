//! spike-battery — thin CLI around mdr-core, kept as a smoke test.

use anyhow::Result;
use mdr_core::read_battery;

fn main() -> Result<()> {
    println!("mdr-companion / spike-battery");
    let r = read_battery("LinkBuds S")?;
    println!();
    println!("═══════════════════════════════════════");
    println!("  {}", r.device_name);
    println!(
        "  L {:3}% {}   R {:3}% {}   case {:3}% {}",
        r.left.percent,
        bolt(r.left.charging),
        r.right.percent,
        bolt(r.right.charging),
        r.case.percent,
        bolt(r.case.charging),
    );
    println!("═══════════════════════════════════════");
    Ok(())
}

fn bolt(charging: bool) -> &'static str {
    if charging { "⚡" } else { "  " }
}
