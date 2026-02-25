//similar a sintaxe de C
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool
}

fn main() {
    // o __ é só para tirar o warning de unused variable
    //declarando nova instância diretamente
    let mut __user1 = User{
        //não precisa ser na ordem
        email: String::from("testeee@teste.com"),
        username: String::from("username"),
        active: true,
        sign_in_count: 1
    };
    //só é possível alterar __user1 se toda a struct for mut
    //não é possível fazer apenas um único campo ser mutável
    let __name = __user1.username;
    __user1.username = String::from("Jorginho");
    
    //declarando nova instância com função
    let __user2 = build_user(
        String::from("teste2@email.com"), 
        String::from("Evenilda"));

    //declarando uma nova intância usando o operador de desestruturação
    //(parecido com o do JS)
    let __user3 = User{
        email: String::from("testeee@teste.com"),
        username: String::from("username"),
        ..__user2//todo o resto é igual ao do user2
    };

    //declarando uma tuple struct
    struct __Color(i32, i32, i32);
    struct __Point(i32, i32, i32);

    let __black = __Color(0, 0, 0);
    let __origin = __Point(0, 0, 0);

    //Color e point recebem os mesmo atributos, mas elas representam informações diferentes
    //que podem ser usadas de maneiras diferentes, a tuple struct permite aglomerar essas informações
    //e diferenciá-las

    calc();

}


fn build_user(email:String, username: String) -> User{
    User{
        email:email, // ou então apenas email,
        username:username, // ou então apenas username,
        active: true,
        sign_in_count: 1
    }
}

//para conseguir imprimir (println!(exemplo)) uma struct ela precisa implementar o trait Debug, ou trait Display,
//isso pode ser feito implementando esses métodos ou usando o macro #[derive(Debug)], apesar de que esse último é mais limitado
//e deve ser usado na forma : println!("{:?}", exemplo) ou println!("{:#?}", exemplo)

#[derive(Debug)]
struct Rectangle{
    width: u32,
    height: u32
}

//é possível definir funções dentro de uma struct usando implementation blocks definidos por impl
impl Rectangle{
    fn area(&self) -> u32{
        self.width * self.height
    }
    fn can_hold(&self, other: &Rectangle) -> bool{
        self.width > other.width && self.height > other.height
    }
}

//é possível fazer múltiplos impl
impl Rectangle{
    //essa é uma função associativam pois não toma &self como parâmetro
    fn square(size: u32) -> Rectangle{
        Rectangle{
            width: size,
            height: size
        }
    }
}


fn calc(){
    let width1 = 30;
    let height1 = 50;
    
    //diretamente
    println!("A área do triângulo é {}", area(width1, height1));
    
    //com tuplas
    let rect = (width1, height1);
    println!("A área do retângulo é {}", area_with_tuples(rect));

    //com struct
    let rect2 = Rectangle{
        width: width1,
        height: height1
    };
    println!("A área do retângulo é {}", area_with_struct(&rect2));
    println!("O retângulo {:#?} tem area {}", rect2, area_with_struct(&rect2));

    //usando o método da struct agora

    println!("O retângulo {:#?} tem area {}", rect2, rect2.area());

    //usando o método can_hold
    let R1 = Rectangle{width:30, height:50};
    let R2 = Rectangle{width:10, height:40};

    println!("R1 pode conter R2? {}", R1.can_hold(&R2));
    println!("R2 pode conter R1? {}", R2.can_hold(&R1));

    let R3 = Rectangle::square(30);

}
fn area(width:u32, height:u32) -> u32{
    width * height
}
fn area_with_tuples(dimensions : (u32, u32)) -> u32{
    dimensions.0 * dimensions.1
}
fn area_with_struct(rectangle: &Rectangle) -> u32{
    rectangle.width * rectangle.height
}