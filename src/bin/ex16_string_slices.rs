// O Conceito
// Em Rust, existem duas formas principais de lidar com texto:
// String: É dona do texto. Ela vive na Heap, pode mudar de tamanho (mutável) e é pesada, pois criar uma String exige pedir memória ao sistema operacional.
// &str: É apenas uma "espiada" (referência) em um texto que já existe em algum lugar. Ela é levíssima (ocupa apenas o tamanho de um ponteiro e o comprimento do texto).
// A regra de ouro de design em Rust diz: Se a sua função interna só precisa ler o texto sem alterá-lo, ela deve receber &str e nunca String.
// Se você passa &str, a sua função aceita tanto referências de strings estáticas quanto referências de String normais (graças a um mecanismo do compilador chamado Coerção de Dereferenciação ou Deref Coercion). Isso evita cópias desnecessárias de memória (clonagem) e deixa seu código infinitamente mais flexível.

// Desafio Prático
// Criar uma função interna de auditoria para o seu indexador. Ela apenas lê o caminho de uma pasta para criar uma linha de log. Você aplicará a boa prática de tipagem usando referências de string.

fn auditoria_remover_pasta(pasta: &str) -> String {
    format!("Log: Removendo indexação do diretório: {}", pasta)
}

fn main(){
    let log_estatico = auditoria_remover_pasta("/home/user/mangas");
    println!("{}", log_estatico);

    let pasta_dinamica: String = String::from("/render/blender/models");
    let log_dinamico = auditoria_remover_pasta(&pasta_dinamica);
    println!("{}", log_dinamico);
}