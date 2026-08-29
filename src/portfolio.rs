use std::fs;

pub struct Coin {
    pub name: String,
    pub amount: f64,
}
pub struct Portfolio {
    pub coins: Vec<Coin>,
}
impl Portfolio {
    pub fn new() -> Self {
        Self {
            coins: Vec::new(),
        }
    }
    pub fn add_coin(&mut self, name: String, amount: f64) {

        for coin in &mut self.coins {
            if coin.name == name {
                coin.amount += amount;
                return;
            }
        }
        let coin = Coin {
            name, 
            amount,
        };
        self.coins.push(coin);
    }
    pub fn list_coins(&self) {
        for coin in &self.coins {
            println!("{} : {}", coin.name, coin.amount);
        }
    }
    pub fn remove_coin(&mut self, coin_name: &str, amount: f64) {
       for coin in &mut self.coins {
            if coin.name == coin_name {
                if coin.amount >= amount {
                    coin.amount -= amount;
                } else {
                    println!("not enough balance"); 
                }
                return;
            }
       }
       println!("coin not found");
    }
    pub fn total_amount(&self) -> f64 {
        let mut total = 0.0;
        for coin in &self.coins{
            total += coin.amount;
        }
        total
    }
    pub fn find_coin(&self, coin_name: &str) {
        for coin in &self.coins {
            if coin.name == coin_name {
                println!(
                    "{} : {}",
                    coin.name,
                    coin.amount
                );
                return;
            }
        }
        println!("coin not found");
    }
    pub fn save_to_file(&self) {
        let mut data = String::new ();

        for coin in &self.coins {
            data.push_str(
                &format!(
                    "{},{}\n",
                    coin.name,
                    coin.amount
                )
            );
        }
        match fs::write(
            "portfolio.txt",
            data
        ){
            Ok(_) => println!("portfolio Saved"),
            Err(_) => println!("Failed to Save"),
            
        }
    }
    pub fn load_from_file(&mut self) {

        let data = match fs::read_to_string("portfolio.txt") {

            Ok(content) => content,

            Err(_) => {
                println!("Failed To Load");
                return;
            }
        };

        self.coins.clear();

        for line in data.lines() {

            let parts: Vec<&str> =
                line.split(',')
                    .collect();

            if parts.len() != 2 {
                continue;
            }

            let name = parts[0].to_string();

            let amount: f64 =
                match parts[1].parse() {

                    Ok(value) => value,

                    Err(_) => continue,
                };

            self.coins.push(
                Coin {
                    name,
                    amount,
                }
            );
        }

        println!("Portfolio Loaded");
    }
    pub fn update_coin(
        &mut self,
        coin_name: &str,
        amount: f64,
    ){
        for coin in &mut self.coins {
            if coin.name == coin_name {
                coin.amount = amount;
                println!("coin Updated");
                return;
            }
        }
        println!("coin not found");
    }
}