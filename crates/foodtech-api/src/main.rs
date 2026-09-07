//! HTTP entry for FoodTech-rs (bed binary; Serenade listen lands next).

use foodtech::kernel_status;
use foodtech_domain::product_name;

fn main() {
    println!("{} ready", product_name());
    println!("{}", kernel_status());
}
