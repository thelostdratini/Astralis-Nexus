# Astralis-Nexus

Ficha de RPG do sistema **Astralis Nexus** para Windows e Android, com combate, artefatos e dados 3D.

![Combate](imagens/combate.png)

## Como usar

### Windows

1. Baixe o [`AstralisNexus.exe`](https://github.com/thelostdratini/Astralis-Nexus/releases/latest/download/AstralisNexus.exe).
2. Abra. No Windows 11 não precisa instalar nada. Se o Windows 10 avisar que falta o WebView2, instale o da Microsoft, que é gratuito.

O Windows pode avisar que o programa é desconhecido, porque ele não tem assinatura digital.

### Android

1. No celular, abra a [última release](https://github.com/thelostdratini/Astralis-Nexus/releases/latest) e baixe o `AstralisNexus.apk`. Precisa de Android 8 ou mais novo.
2. Toque no arquivo e permita a instalação quando o Android pedir. Ele avisa porque o app não vem da loja.

## Atualizar

A partir da versão 1.1, o programa avisa ao abrir quando há versão nova. Clique em **Atualizar**: ele baixa, troca o arquivo e abre de novo. As fichas não mudam. Também dá para usar **Procurar atualização**, no fim do menu.

No Android funciona do mesmo jeito a partir da versão 2.7. Na primeira vez, o celular pede para permitir que o Astralis instale apps, e pode pedir uma confirmação. As fichas continuam. Quem tem a 2.4 ou anterior precisa baixar o app novo à mão uma vez e instalar por cima, sem desinstalar. As versões 2.5 e 2.6 saíram só para Windows.

Quem ainda tem a 1.1, 1.2 ou 1.3 precisa baixar a 1.4 à mão uma vez. Depois disso, volta a ser automático.

Para isso, o programa lê o arquivo `versao.txt` da última [release](https://github.com/thelostdratini/Astralis-Nexus/releases). Nenhum dado das fichas é enviado para isso.

## Onde ficam as fichas

As fichas são salvas sozinhas em `Documentos\Astralis Nexus`. Elas ficam só no seu computador, a não ser que você ligue a **Mesa online** ou as **Fichas na nuvem**.

No Android, ficam dentro do aplicativo e são apagadas se ele for desinstalado. As fichas do celular e do computador são separadas. Para levar uma ficha de um para o outro, use **Enviar ficha** e **Receber ficha** no menu.

## Mesa online e fichas na nuvem

Ficam na aba **Mesa online**, são opcionais e não pedem cadastro: quem tem o código entra.

- **Mesa:** quem cria manda o código de 8 letras e números. O servidor guarda o alvo, as últimas rolagens e, de cada jogador, nome, nível, classe, arma, Vida e Energia. A mesa some depois de 30 dias parada.
- **Cargos:** quem cria a mesa é o mestre, e quem entra com o código da mesa é jogador. O mestre vê e muda a ficha que cada jogador está usando enquanto os dois estão na mesa; a ficha passa pelo servidor e não fica guardada nele. O jogador só usa a própria ficha. Quem tem o código do mestre também entra como mestre.
- **Fichas na nuvem:** guarda as fichas, as imagens, a tabela de níveis e as regras importadas. Quem tem o código de 20 letras e números abre, muda e apaga as fichas, e um código perdido não pode ser recuperado. **Apagar tudo da nuvem** remove tudo do servidor.

## O que tem

- **Ficha e Personagem:** atributos, status calculados, arma, rank e imagens.
- **Inventário:** mochila com Nexis (o dinheiro), fotos e quantidades. **Do estoque** põe itens prontos ou criados por você; os da tag Mestre só aparecem para o mestre da mesa.
- **Combate:** acerto, crítico, reações elementais, habilidades, efeitos no alvo, bônus temporários, vida do alvo e registro.
- **Habilidades personalizadas:** criadas por você, com dado, efeito temporário, bônus e efeitos no alvo.
- **Informações adicionais:** o que faz cada Visão, Caminho, arma e reação.
- **Dados 3D:** giram, quicam e fazem som; os das reações usam as cores dos elementos.
- **Set:** artefatos de 3 a 5 estrelas, com principal, secundários e Pontos de Aprimoramento por peça.
- **Memosprite:** aparece para quem segue a Recordação.
- **Habilidades, Nível e XP:** custos de energia, tabela de níveis editável, ganhar e remover XP. Cada remoção volta no máximo 1 nível.
- **Regras:** podem ser importadas de novo a partir da planilha do sistema.

![Set](imagens/set.png)

![Ficha](imagens/ficha.png)

## Compilar

Precisa do [Rust](https://rustup.rs).

```
cargo test -p nucleo
cargo build --release -p astralis
```

Para ver as telas no navegador: `cargo run -p nucleo --example servidor -- pasta-de-teste 8771`. No fim, escreva `celular` para a versão de celular.

Para o Android, com o Android SDK, o NDK e o Java 17, dentro de `src-tauri`:

```
cargo tauri android build --apk --target aarch64 armv7
```

Sem a chave do projeto (`ASTRALIS_CHAVE` e `ASTRALIS_SENHA`), o app sai com a assinatura de teste e não atualiza por cima do publicado.

O servidor fica em `servidor/` e roda no Cloudflare Workers. Para testar no computador, com o Node.js e o Wrangler, dentro de `servidor`:

```
wrangler dev --port 8787
node testes/servidor.mjs http://127.0.0.1:8787 limite
```

Com ele rodando, `ASTRALIS_SERVIDOR=http://127.0.0.1:8787` faz o programa e o teste `nuvem` usarem o servidor local. Para publicar: `wrangler deploy`.

O executável e o app não ficam no repositório. Para lançar uma versão:

1. Mude a `version` em `nucleo/Cargo.toml` e `src-tauri/Cargo.toml`, e também a `version` e o `versionCode` em `src-tauri/tauri.conf.json`.
2. Escreva a seção da versão em `NOVIDADES.md`.
3. Envie uma tag com o mesmo número, como `v2.0`. O GitHub testa, compila e cria a release com o `AstralisNexus.exe`.
4. Com a release pronta, envie um ramo `app-2.0` (com o número da versão) contendo o `AstralisNexus.apk` assinado. O GitHub confere, anexa à release e apaga o ramo.

| Pasta | Conteúdo |
|---|---|
| `nucleo/` | regras, contas, dados, som, fichas e atualização |
| `ui/` | telas, cenários e ícones |
| `src-tauri/` | janela do Windows e app de Android |
| `testes/` | testes das telas |
| `servidor/` | mesa online e fichas na nuvem, no Cloudflare |

## Licença

Código sob a licença [MIT](LICENSE). Projeto de fã, inspirado no visual de Genshin Impact e sem ligação com a HoYoverse.
