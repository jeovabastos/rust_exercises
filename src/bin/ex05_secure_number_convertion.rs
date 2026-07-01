// Exercício 05 - Conversão Segura de Números (clamp e as)

// O Conceito
// Em Rust, converter tipos primitivos usando a palavra-chave as (ex: meu_f32 as u8) é muito rápido, mas esconde um perigo. Se o número flutuante for maior do que o limite do inteiro (um u8 só aguenta até 255), a conversão direta pode truncar o número ou causar comportamentos bizarros dependendo da arquitetura.
// Para evitar que um número estoure e quebre os limites da memória, usamos o método .clamp(min, max). Ele funciona como uma "parede de segurança": se o número for menor que o mínimo, ele vira o mínimo; se for maior que o máximo, ele vira o máximo.

// Desafio
// simular um processador de áudio, recebendo o volume atual em números decimais (f32 de 0.0 a 1.0) e convertendo isso para a escala padrão de áudio digital de 16-bits (i16, que vai de -32768 a 32767)

fn converter_volume_para_i16(volume_f32: f32) -> i16 {
    let multiplicado = volume_f32 * 32767.0;

    multiplicado.clamp(-32768.0, 32767.0) as i16
}

fn main(){
    let vol_normal = converter_volume_para_i16(0.5);
    println!("Volume normal (0.5): {}", vol_normal);

    let vol_estourado = converter_volume_para_i16(1.5);
    println!("Volume estourado (1.5): {}", vol_estourado);

    let vol_negativo = converter_volume_para_i16(-2.0);
    println!("Volume negativo (2.0): {}", vol_negativo);
}