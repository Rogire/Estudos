fn main() {
    let mut x = 5;
    println!("O valor de x é: {}", x);
    x = 6;
    println!("O valor de x é: {}", x);

    //todas as váriaveis de rust são definidas como imutáveis por padrão
    //para tornar uma variável mutável, basta colocar mut antes dela
    //no entanto isso não é possível com constantes, além disso váriaveis
    //comuns podem ter o tipo inferido dinamicamente pelo rust compiler
    //ao serem declaradas sem definição de tipo, mas constantes não e
    //elas não podem receber como valor o resultado de uma função
    const MAX_POINTS: u32 = 100_000;
    println!("O valor de MAX_POINTS é: {}", MAX_POINTS);


    //shadowing é a conversão de uma variável de um valor e/ou tipo
    //para outro mas sem perder o valor original, pela redeclaração da variável
    let y = 12;
    println!("O valor de y é: {}", y);
    let y = 6;
    println!("O valor de y é: {}", y);
}
