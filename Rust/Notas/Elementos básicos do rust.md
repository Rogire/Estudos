# Váriaveis

Váriaveis em Rust são definidas utilizando a palavra chave let e são, por padrão, declaradas como imutáveis mas podem ser colocadas como mutáveis 
utilizando a palavra chave mut

```rust
  //imutável
  let x = 5;
  //erro de compilação
  x = 12;
  
  //mutável
  let mut y = 6;
  //sem erros
  y  = 12;
```

Váriaveis podem ser declaradas sem ter seu tipo especificado, nesses casos a definição do tipo é feita pelo rust compiler

```
let valor = 12; //tipo i32
let res:bool = false; // tipo especificado 
```

Shadowing é um tipo de cast que permite mudar o valor de uma variável imutável ao declará-la denovo com um novo tipo, nesse caso nenhuma das instâncias da variável nem a atual nem a antiga perdem sua imutabilidade

```
//Shadowing
let x = 12;
let x = 25;

//ao final o valor de x é 25
```


constantes em rust podem ser declaradas usando a palavra chave const, a diferença entre constantes e a declaração padrão de variáveis imutáveis são:
- constantes não podem ser declaradas sem definir o seu tipo
- contantes não podem ser declaradas como mut
- constantes não podem receber retorno de funções

```rust
//erro de compilação
const val = 12;
const val:i32 = teste();

//sem erros
const valor: i32 = 12; 
```



# Tipos de Dados

Os tipos de dados do Rust se dividem em **Scalers,Compounds**

## O tipo Scaler é formado pelas classes primitivas: 
- Integers
  - Formas de representar integers:
    - Decimal
    - Hexadecimal
    - Octal
    - Binário
    - Byte
  - Integers overflow: overflow de número como qualquer outro, se o valor atribuído for maior do que o MAXINT associados aquele tamanho de int (8,16,32,... bits) ocorre overflow
- Floats
- Booleans
- Characters

## O tipo de compound é formado por grupos de valores:
- Tuplas: Listas que aceitam tipo variados
  - O acesso ao valor de uma tupla é feito com desestruturação:
```rust
let tup = ("Aaaaa", 152);
let ("str",num) = tup;
let numV = tup.1
```

- Arrays: Listas que aceitam um único tipo, declaradas com tamanho fixo
  - Algumas funções inteligentes já são built-in
```rust
let arr = [10,11,15];
let val1 = arr[1];

//cria um array com 8 posições, todas inicializadas com 0
let arr2 = [0;8;]
```
- Vectors: Listas flexíveis de tamanho variável

# Funções

Funções tem declaração de retorno similar com a python na forma fn ()-> tipo{}, além disso 
em rust a última expressão de uma função é implicitamente um retorno **e** **nesses** **casos** **a** **última** **linha**
**não** **possui** **ponto** **e** **vírgula**

Funções em rust tem que ser minúsculas e usar camel case
```rust
fn even(val:i32)->bool:
  let res = val %2 == 0;
  return res;
//também poderia ser
fn even(val:i32)->bool:
  let res = val %2 == 0;
  res
//também poderia ser
fn even(val:i32)->bool:
  val %2 == 0;
  
```

# Fluxo de controle

Os tipos de fluxo em rust são:
- loop (para com break ou return)
```rust
loop{
  doSomething();
  break;
}
```
- while (clássico while)
```rust
while(i<100){
  doSomething();
  i+=1;
}
```

- for e for in: a sintaxe do for aqui se afasta da do c e é muito
mais próxima do python
```rust
for element in a.iter(){
  doSomething();
}
for i in 1..10{
  doSomething();
}
```

# Ownership do Rust
Para lidar com manipulação de memória Rust faz uma abordagem diferente do Garbage Collector, ou deixar puramente na mão do programdor, ele implementa o sistema de Ownership e asseguração de segurança da memória, que funciona como um meio termo entre as duas abordagens, o programador ainda consegue fazer manipulação direta da memória do computador e tem total certeza de que o programa gerado não contém inseguranças de memória, no entando para isso, é necessário seguir a padronização de segurança do Rust.

Regras do Ownership:
- Cada valor no Rust tem uma váriavel relacionada que é dita seu owner (dono)
- Um valor não pode ter mais de um owner
- Quando o owner sai de escopo, seu valor relacionado é dropado da memória (liberado)

## Escopo, Heap e Stack
A Stack é uma estrutura de dados fixa, na forma de uma pilha onde variáveis, funções e outros elementos do código são armazenados e removidos no modelo FIFO, seus blocos tem tamanho fixo e dessa forma, apenas os tipos primitivos(também de tamanho fixo) podem ser armazenados diretamente nela. Variáveis declaradas sempre são salvas na Stack

A heap é uma estrutura de dados mais flexível que a Heap, não possui uma ordenação fixa nos seus elementos então é possível armazenar tipos de dados que possuem tamanho variável

Ao tentar fazer uma atribuição como
```rust
let s = String::from("oiee");
```
o que acontece é que a variável s é salva na Stack, mas seu conteúdo que é o array formado a partir da classe String está salvo na Heap, e no bloco de memória reservado para s na Stack há um ponteiro que aponta para ele.  

Ao tentar copiar uma variável para outra duas coisas podem acontecer:
```rust
  let stack = "esse vai na stack";
  let heap = String::from("Esse vai na heap");

  let s = stack; //s = stack = "esse vai na stack"; 
  let k = heap; // k = heap e heap sai de escopo
```

Isso ocorre pois como heap recebe uma String, seu valor é alocado na heap pois cresce dinamicante, e o componente da stack que representa seu conteuúdo é um ponteiro, ao tentar copiar o valor de heap para k dessa forma é como se agora houvesse dois ponteiros apontando para o mesmo endereço de memória, o que pode gerar erros e vai contra as regras de ownership, então o valor de heap é dito "movido" para k e sai de escopo.

O escopo de uma variável vai da sua declaração até o momento em que o bloco em que ela foi inserida termina, ou até ser movida.

é possível copiar o valor de um tipo dinamico usando .clone()
```rust
let heap = String::from("esse vai");
let s = heap.clone();

//s = heap
```

Nesse caso a uma nova estrutura igual a de heap é alocada na memória e s aponta para ela.

Passar uma variável para uma função também a move.

```rust

fn main(){
  {
    let s = "teste";
  }//Escopo de s acaba aqui

  let k = String::from("ola");

  let p = doSomething(k); // Escopo de k acaba aqui
}

```

é possível passar uma váriavel para uma função sem terminar com o seu escopo usando uma referência

```rust
  
  fn doSomething(tst:&String)
  {
    println!(tst)
  }
  
  let k = String::from("ola");
  doSomething(&k);
  //o escopo de k ainda é válido
```
As referências, assim como as variáveis são por padrão imutáveis então nesse caso doSomething não consegue alterar o valor de k, para isso basta usar mut na variável k e nas declarações de referência

```rust
  
  fn doSomething(tst:&mut String)
  {
    println!(tst)
  }
  
  let mut k = String::from("ola");
  doSomething(&mut k);
  //o escopo de k ainda é válido
```

Aspectos importantes sobre referências:
- !! Importante: Uma variável só pode ter UMA referência mutável por escopo
- Ao usar uma referência imutável, não é possível declarar uma referência mutável após isso(mesmo se a variável for mutável), isso é, não pode haver uma referência mutável e imutável de uma variável ao mesmo tempo em um mesmo escopo
- Uma variável pode ter n referências imutáveis
```rust
  let mut k = String::from("ola")
  let k1 = &k;
  let k2 = &mut k;
//erro
```
O exemplo:
```rust
  let mut k = String::from("ola")
  let k1 = &k;
  let k2 = &k;

  println!("{},{}",k1,k2); // o escopo de k1 e k2 acaba aqui
  let k3 = &mut k;
  println!("{}",k3);
  
//sem erros
```
é possível pois como k1 e k2 são movidos para a função println diretamente, o escopo deles acaba e quando k3 é declarado não há referências imutáveis de k no escopo

# Slices

Slices são um tipo de manipulação de arrays (similiar ao list-comprehension do Python) que permite fazer uma cópia de uma seção de um array mover ele

```rust
let s1 = String::from("String 1!");
let s2 = "String 2";
let i1 = [1,2,3,4,5];

let ps1 = &s1[0..6]; // ps1 = "String", o último index não entra
let ps2 = &s1[6..8]  // ps2 = " 1"
let psfull = &s1[..]; // copia todo o s1
/*
  também poderia ser:
  let ps1 = &s1[..6]; se parte do começo pode omitir o 0
  let ps2 = &s1[6..]; se vai até o final pode omitir o tamanho
*/

// as mesmas operações são válidas com string literals 
let ps21 = &s2[0..6];
let ps22 = &s2[6..8]
let ps2full = &s2[..]; 

// além disso é possível converter String para &str em runtime

fn doSomething(word:&str){...};

doSomething(&s1); //válido
doSomething(s2);  //válido


// as mesmas operações são válidas com inteiros
let is1 = &i1[0..6];
let is2 = &i1[6..8]
let isfull = &i1[..]; 


//assim como com quaisquer outros tipos de arrays
```

No caso de string literals, eles são necessariamente string slices na do binário na memória.