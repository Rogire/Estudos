// é possível importar múltiplos módulos de uma vez similar a JS
use rand::{Rng,CrytoRng, ErrorKind::Transient};

use std::io::{self,Write};
use::std::io::*;

//Módulos são blocos de códigos que podem ser categorizados e agrupados
//funciona como o sistema de pastas em um sistema
//módulos podem ser publicos ou privados, e por padrão eles são privados em sua declaração
//além disso todos os seus structs (e todos os valores dentro do struct), enum, trait, funções, modulos, 
//etc vem como privados também, para alternar qualquer um deles para público deve ser usando a palavra chave pub

mod fachada;


fn servir_o_pedido(){}
mod cozinha{
    fn arruma_ordem(){
        ordem();
        //super referencia o módulo pai do atual
        //nesse caso o pai é o global
        super::servir_o_pedido();
    }
    fn ordem_preparo(){}

    pub struct cafe_da_manha{
        pub torrada:String,
        pub fruta:String
    }

    impl cafe_da_manha{
        pub fn verao(torrada:&str)->cafe_da_manha{
            cafe_da_manha{
                torrada: String::from(torrada),
                fruta: String::from("banana")
            }
        }
    }

    pub enum bebida{
        Suco,
        Agua,
        Refrigerante,
        Cerveja
    }
}

pub fn comer(){
    crate::fachada::servico::receber_pedido();
    fachada::servico::servir_pedido();
    fachada::servico::receber_pagamento();

    let mut refeicao = cozinha::cafe_da_manha::verao("Pão");
    let suquinho = cozinha::bebida::Suco;
    let breja = cozinha::bebida::Cerveja;

}
//o use crate coloca o crate selecionado em escopo 
use crate::fachada;

// em rust a visibilidade do código presente no arquivo vem padrão como privada também
// então para fazer com que código externo em outros arquivos consigam acesso é necessário
// usar o o pub no use crate
pub use crate::fachada::espera;


fn exemplo(){
    espera::adiciona_lita();
    espera::sentar_na_mesa();
}
