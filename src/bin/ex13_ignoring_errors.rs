// Exercício 13 - Ignorando Erros de Forma Intencional com .ok()
// O Conceito
// Em Rust, o compilador te obriga a tratar todo Result. Se você simplesmente deixasse a query ali sem nada, ele daria um aviso (warning) dizendo que você ignorou um resultado que pode conter um erro.
// A forma elegante de dizer "Eu sei que isso pode dar erro, mas eu não ligo" é usando o método .ok(). Ele transforma um Result<T, E> em um Option<T>, jogando o erro fora e convertendo-o em um simples None, permitindo que o código siga em frente sem travar e sem gerar avisos no compilador.

// Desafio Prático
// Vamos simular o fechamento do seu app. Você quer tentar limpar uma pasta temporária de miniaturas. Se a pasta existir, ótimo, ela é limpa. Se ela não existir ou estiver bloqueada, o app deve fechar do mesmo jeito sem dar crash.

fn deletar_arquivo_temporario(caminho: &str) -> Result<(), String> {
    if caminho == "existente.txt" {
        Ok(())
    }else{
        Err("Arquivo inexistente".to_string())
    }
}

fn encerrar_app() -> String {
    println!("Encerrando app...");

    deletar_arquivo_temporario("cache_antigo.txt").ok();

    "App encerrado com sucesso".to_string()
}

fn main(){
    let resultado_encerramento = encerrar_app();
    println!("Resultado: {}", resultado_encerramento);
}