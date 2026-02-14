//use: import de bibliotecas
use std::io;
//dependencias fora do std precisam ser adicionadas no Cargo.toml, e após isso o projeto
//precisa ser buildado novamente
use rand::Rng;
use std::cmp::Ordering;
use colored::*;
fn guessing_game(secret_number: u32)->bool{
    println!("Digite um número:");
    let mut guess = String::new();
    io::stdin().read_line(&mut guess).expect("Falhou em ler a linha");

    //guess mut e guess são diferentes mesmo tendo o mesmo nome
    // guess:u32 quando guess foi declarada como String é uma conversão do tipo shadowing
    let guess: u32 = match guess.trim().parse(){
        Ok(num) => num,
        Err(_) => return false,
    };
    
    match guess.cmp(&secret_number){
        Ordering::Less => {
            println!("{}","Muito abaixo".red());
            return false;
        },
        Ordering::Greater =>{ 
            println!("{}","Muito acima".red());
            return false;
        },
        Ordering::Equal => {
            println!("{}","Acertou".green());
            return true;
        },
    }
}
fn main() {
    //let: declaração de variável
    //mut: variável mutável, pois por padrão todas as variáveis são imutáveis(constantes)
    let secret_number = rand::thread_rng().gen_range(1,101);

    loop{
        if guessing_game(secret_number){
            break;
        }
    }
}

