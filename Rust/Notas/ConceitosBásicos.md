## Váriaveis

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



## Tipos de Dados

Os tipos de dados do Rust se dividem em **Scalers,Compounds**

### O tipo Scaler é formado pelas classes primitivas: 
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

### O tipo de compound é formado por grupos de valores:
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

## Funções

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

## Fluxo de controle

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