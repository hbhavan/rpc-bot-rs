
pub fn dotenv_startup() {
    println!("Reading .env");
    dotenvy::dotenv().ok();
}
