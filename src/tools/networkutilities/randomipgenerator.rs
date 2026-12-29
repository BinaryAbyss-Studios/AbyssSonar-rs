use rand::RngExt;

pub fn generate(limit: u64){
    for _ in 0..limit {
        let mut random = rand::rng();
        let digit1 = random.random_range(1..=255);
        let digit2 = random.random_range(1..=255);
        let digit3 = random.random_range(1..=255);
        let digit4 = random.random_range(1..=255);

        println!("{}.{}.{}.{}", digit1, digit2, digit3,digit4);
        let _ = limit + 1;
    }   
}