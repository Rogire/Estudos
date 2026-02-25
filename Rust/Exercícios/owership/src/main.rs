fn main() {
    let mut s = String::from("hello");
    let mut teste = "opa";
    let r1 = &s;
    let r2 = &s;

    println!("{}, {}",r1,r2);   //o escopo de r1 e r2 acaba aqui, porque ao passar eles para a função println
                                //eles são dropados do escopo de main

    let r3 = &mut s;
    r3.push_str(", world");

    println!("{}", r3);
}

// %MyGu8s3%w*L^Q