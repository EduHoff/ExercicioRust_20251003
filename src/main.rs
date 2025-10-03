use std::{io, process::Command};

fn clear() {
    if cfg!(target_os = "windows") {
        Command::new("cmd").args(&["/C", "cls"]).status().unwrap();
    } else {
        Command::new("clear").status().unwrap();
    }
}

fn is_prime(num: &i32) -> bool {
    let mut i: i32 = 1;
    let mut count: i32 = 0;

    while i <= *num {
        if num % i == 0 {
            count += 1;
        }
        i += 1;
    }

    if count == 2 {
        return  true;
    }else {
        return false;
    }
    
}
fn main() {
    clear();
    println!("Digite um número inteiro positivo para verificase se ele é primo: ");

    let mut num: String = String::new(); 

    io::stdin()
        .read_line(&mut num)
        .expect("Falha ao ler linha");

    let mut num: i32 = match num.trim().parse() {
        Ok(num) => num,
        Err(_) => 1,
    };

    if num < 0{
        num = num.abs();
    }

    if is_prime(&num){
        println!("{num} é primo!");
    }else {
        println!("{num} não é primo!");
    }
}
