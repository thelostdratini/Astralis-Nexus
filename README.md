# Astralis-Nexus

Ficha de RPG do sistema **Astralis Nexus** em um programa para Windows, com combate, artefatos e dados 3D.

![Combate](imagens/combate.png)

## Como usar

1. Baixe o [`AstralisNexus.exe`](AstralisNexus.exe).
2. Abra. Não precisa instalar nada no Windows 10 ou 11.

O Windows pode avisar que o programa é desconhecido, porque ele não tem assinatura digital.

## Atualizar

A partir da versão 1.1, o programa avisa ao abrir quando há versão nova. Clique em **Atualizar**: ele baixa, troca o arquivo e abre de novo. As fichas não mudam. Também dá para usar **Procurar atualização**, no fim do menu.

Para isso, ele lê o arquivo `versao.txt` deste repositório. Nenhum dado das fichas é enviado.

## Onde ficam as fichas

As fichas são salvas sozinhas em `Documentos\Astralis Nexus`. Elas ficam só no seu computador.

## O que tem

- **Ficha e Personagem:** atributos, status calculados, arma, rank e imagens.
- **Combate:** acerto, crítico, reações elementais, bônus temporários, vida do alvo e registro.
- **Dados 3D:** giram, quicam e fazem som; os das reações usam as cores dos elementos.
- **Set:** artefatos de 3 a 5 estrelas, com principal, secundários e Pontos de Aprimoramento por peça.
- **Memosprite:** aparece para quem segue a Recordação.
- **Habilidades, Nível e XP:** custos de energia, tabela de níveis editável.
- **Regras:** podem ser importadas de novo a partir da planilha do sistema.

![Set](imagens/set.png)

![Ficha](imagens/ficha.png)

## Compilar

Dê dois cliques em `compilar.bat`. Ele usa o compilador do .NET Framework que já vem no Windows.

| Pasta | Conteúdo |
|---|---|
| `src/` | código: regras (`Nucleo.cs`), telas (`App.cs`), dados 3D (`Dados3D.cs`), som (`Som.cs`) e atualização (`Atualizacao.cs`) |
| `res/` | cenários, ícones, visual e regras do sistema |
| `testes/` | testes das regras e do som |

## Licença

Código sob a licença [MIT](LICENSE). Projeto de fã, inspirado no visual de Genshin Impact e sem ligação com a HoYoverse.
