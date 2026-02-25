// enums são definidas com a palavra chave enum, e podem armazenar dados na declaração
enum IpAddressKind{
    V4(u8,u8,u8,u8),
    V6(String),
}

enum Message{
    Quit,
    Move{x:i32, y:i32},
    Write(String),
    ChangeColor(i32,i32,i32)
}

// enums podem possuir funções e para isso é feito da mesma forma que em structs
//usando blocos de implementação impl

impl IpAddressKind{
    fn doSomething(){
        println!("Funciona!");
    }
}

// enums podem ser usadas em structs
struct IpAddr{
    kind: IpAddressKind,
    address:String
}

//em Rust não existe o valor null por padrão, então os enums opcionais podem ser usados para isso
//um enum opcional é criado com o tipo genérico T
//enums opcionais sempre são colocados no escopo do programa por padrão
//enum Option<T>{
//    Some(T),
//    None
//}


#[derive(Debug)]
enum valor_nota{
    De2,
    De5,
    De10,
    De20,
    De50,
    De100,
    De200,
}

enum moeda{
    Centavo,
    Pix,
    Nota(valor_nota),
}


fn main() {
    let four = IpAddressKind::V4;
    let six = IpAddressKind::V6;

    let localhost : IpAddr = IpAddr{
        kind: IpAddressKind::V4(127,0,0,1),
        address: String::from("127.0.0.1")
    };

    //enums opcionais

    let num = Some(5);
    let str = Some("uma string ai");
    let absent: Option<i32> = None; // Rust aceita o tipo Option mesmo sem ter definido um enum para isso

    let x:i8 = 5;
    let y:Option<i8> = Some(5);
    //unwarp retorna o valor dentro do enum
    let sum = x + y.unwrap_or(0);
    
    valor(moeda::Nota(valor_nota::De200));
}


fn valor(moeda:moeda) ->u8{
    match moeda{
        moeda::Centavo =>{ 
            println!("Centavo");
            1
        },
        moeda::Pix => {println!("Pix");5},
        moeda::Nota(valor) => {println!("Nota de {:?}",valor); 30},
    }
}


fn soma1(x:Option<i32>)->Option<i32>{
    match x{
        //None => None,
        _=>None, //o _ serve para matchear qualquer coisa diferente das selecionadas, mas nao retorna nada
        Some(i) => Some(i+1),
    }
}