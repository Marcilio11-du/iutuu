# Identidade visual

Conceito: **caderno de estudo**. Papel quente e tinta escura, linhas finas, azul-tinta como estrutura e azul vivo para as acções; o âmbar só na actividade. Duas versões completas, **clara** (papel) e **escura** (tinta), com alternador na conta; por defeito segue o sistema.

Tudo aqui é uma **proposta** do ponto de partida: o designer pode afinar, mantendo os contrastes (§2) e o conceito.

## 1. Cores

### Proporção 60-30-10

| Parte | Cor | Onde |
| --- | --- | --- |
| **60%** | Neutros: papel (claro) ou tinta (escuro) | Fundo, áreas de leitura, texto |
| **30%** | **Azul-tinta** (profundo) | Claro: coluna de navegação, cartão «Continuar», área do leitor. Escuro: todas as superfícies (cartões, painéis, coluna) |
| **10%** | **Azul vivo** (`primario`) | Tudo o que é acção ou estado activo: botões, barras e anéis de progresso, ligações, foco, fita, emblemas, ícone activo |

**O âmbar já não é cor de marca.** Fica reservado à **grelha de actividade** e aos **pontos do streak**, para a «actividade» ter uma cor só sua. Em mais nenhum sítio: botões, progresso, fita, emblemas e foco são azuis.

Os neutros são **quentes** (papel e tinta, não branco e preto puros) para manter o conceito de caderno; trocá-los por branco e preto é só mudar `fundo` e `tinta`.

### Tokens

| Token | Claro | Escuro | Uso |
| --- | --- | --- | --- |
| `fundo` | `#F6F1E7` | `#14130F` | Fundo da página |
| `superficie` | `#FBF8F1` | `#16233F` | Cartões e painéis (no escuro é o azul) |
| `tinta` | `#1B1A17` | `#EFE9DA` | Texto principal |
| `tinta-suave` | `#5E5A50` | `#A8A190` | Texto secundário, legendas |
| `linha` | `#DDD5C3` | `#2D3B5B` | Divisores, contornos decorativos, trilho das barras |
| `linha-forte` | `#8F8774` | `#5F7096` | Contornos de campos e controlos |
| `azul` | `#14213D` | `#16233F` | Estrutura (os 30%): coluna, cartão de destaque, leitor |
| `sobre-azul` | `#F6F1E7` | `#EFE9DA` | Texto sobre o azul |
| `sobre-azul-suave` | `#C9CFDD` | `#A8A190` | Texto secundário sobre o azul |
| `primario` | `#2548B8` | `#8CA7E8` | Botão principal, progresso, ligações, foco, fita, emblemas |
| `sobre-primario` | `#F6F1E7` | `#0E1830` | Texto dentro do botão principal |
| `primario-claro` | `#8CA7E8` | `#8CA7E8` | O mesmo papel, mas **sobre superfícies azuis** (botão, progresso e fita dentro do cartão «Continuar») |
| `sobre-primario-claro` | `#14213D` | `#0E1830` | Texto dentro de um botão `primario-claro` |
| `ambar` | `#F2A900` | `#F2B63A` | **Só** grelha de actividade e streak |
| `perigo` | `#B23A1E` | `#FF7A5C` | Erros e zona de perigo |
| `sucesso` | `#2F6B3B` | `#7FC28A` | Aula concluída, confirmações |

`perigo` e `sucesso` só aparecem com significado, e **sempre com ícone ou texto**, nunca só por cor.

### Contrastes verificados (WCAG 2.2)

| Par | Claro | Escuro | Mínimo |
| --- | --- | --- | --- |
| `tinta` sobre `fundo` | 15,5 | 15,4 | 4,5 |
| `tinta-suave` sobre `fundo` | 6,1 | 7,2 | 4,5 |
| `primario` sobre `fundo` | 6,9 | 7,8 | 4,5 |
| `primario` sobre `superficie` | 7,3 | 6,5 | 4,5 |
| `sobre-primario` sobre `primario` | 6,9 | 7,4 | 4,5 |
| `sobre-azul` sobre `azul` | 14,2 | 12,9 | 4,5 |
| `sobre-azul-suave` sobre `azul` | 10,2 | 6,1 | 4,5 |
| `primario-claro` sobre `azul` | 6,7 | 6,5 | 3 (barras) e 4,5 (texto) |
| `sobre-primario-claro` sobre `primario-claro` | 6,7 | 7,4 | 4,5 |
| `perigo` sobre `fundo` | 5,3 | 7,3 | 4,5 |
| `sucesso` sobre `fundo` | 5,7 | 8,8 | 4,5 |
| `linha-forte` sobre `fundo` (claro) / `azul` (escuro) | 3,2 | 3,2 | 3 (componentes) |

O `ambar` não é usado para texto. A grelha não depende só da cor: cada dia tem a contagem de minutos ao focar ou tocar, e existe uma alternativa de texto para leitores de ecrã.

Quem alterar uma cor tem de refazer esta tabela.

## 2. Tipografia

Fontes livres (Google Fonts), com acentos do português completos, para alojar no próprio servidor.

| Papel | Fonte proposta | Uso |
| --- | --- | --- |
| Títulos | **Bricolage Grotesque** (600 a 700) | Títulos de página, de curso, números grandes |
| Interface e texto | **Instrument Sans** (400, 500, 600) | Menus, botões, parágrafos, formulários |
| Código | **JetBrains Mono** (400, 500) | Código, tempos, marcas na linha do tempo, números da grelha |

Escala (px) e altura de linha:

| Nível | Tamanho | Linha | Uso |
| --- | --- | --- | --- |
| Display | 48 | 1,1 | Saudação do Início |
| H1 | 36 | 1,15 | Título de página |
| H2 | 28 | 1,2 | Secção |
| H3 | 22 | 1,3 | Cartão, painel |
| Corpo | 16 | 1,6 | Texto corrente (mínimo no telemóvel: 16) |
| Pequeno | 14 | 1,5 | Metadados, legendas |
| Micro | 12 | 1,4 | Etiquetas, só quando indispensável |

Texto corrente com no máximo **70 caracteres por linha**. Texto de descrições e do assistente alinhado à esquerda.

## 3. Espaçamento, formas e profundidade

- **Base de 4 px.** Passos: 4, 8, 12, 16, 24, 32, 48, 64.
- **Cantos:** 6 px (campos, botões), 12 px (cartões), 999 px (etiquetas e anéis).
- **Linhas em vez de sombras:** cartões com contorno de 1 px em `linha`; a elevação aparece só em menus e diálogos, com sombra suave.
- **Grelha:** 12 colunas no computador, 8 no tablet, 4 no telemóvel; margens de 24 px no computador e 16 px no telemóvel.
- **Textura:** a página pode ter um quadriculado muito subtil (`linha` a 30%) apenas na grelha de actividade e em estados vazios. Não em fundos de leitura.

## 4. Elementos próprios

### A fita
Marcador de livro em `primario` (em `primario-claro` quando está sobre uma superfície azul), com 12 px de largura e uma ponta em «V» invertido. Aparece no canto de um cartão ou ao lado de uma aula para indicar **onde ficaste**. Na linha do tempo do vídeo, é a marca da posição guardada.

### Linha do tempo viva
A barra do leitor, com o progresso em `primario`, mostra, por cima do progresso: pontos (notas), losangos (perguntas ao assistente) e traços finos (limites de capítulos, se existirem). Ao passar o rato ou focar: mostra o texto curto e o tempo. Um clique leva a esse ponto.

### Grelha de actividade
Quadriculado de 7 linhas (dias da semana) por 53 colunas (semanas), com células de 12 px e 3 px de intervalo (telemóvel: últimos 6 meses). Cinco níveis de intensidade em `ambar` (do vazio, na cor `linha`, ao pleno); **o nível não depende só da cor**: o dia mostra a contagem de minutos ao focar ou tocar. Dias de descanso aparecem com um traço dentro da célula. O dia de hoje tem contorno em `tinta`.

### Streak
Número grande em fonte de títulos com a palavra «dias» por baixo, e uma fila de 7 pontos com a semana, em `ambar` (como a grelha). Detalhes de tom em §6.

## 5. Movimento

- Transições de 120 a 200 ms, curva suave (*ease-out*); nada de rebotes.
- Só animamos: foco, abrir e fechar painéis, preencher progresso e a chegada de um marco do streak.
- Respeitar **`prefers-reduced-motion`**: sem animações, só mudança de estado.

## 6. Tom das mensagens

- Português claro, directo, tratamento por «tu»; sem gíria excessiva.
- **Streak:** celebra o que foi feito, nunca a perda. Em vez de «Perdeste a tua sequência de 42 dias», usa «Estudaste 42 dias seguidos. Vamos para mais?».
- Marcos com uma pequena celebração em 7, 30, 100 e 365 dias.
- Lembretes, não insistência; nunca mais do que um por dia.
- **Erros:** dizem o que aconteceu e o que fazer. Sem culpa nem códigos.
- **Sessão terminada** noutro dispositivo: «Entraste noutro dispositivo e esta sessão foi terminada, porque a conta permite duas sessões ao mesmo tempo.»

## 7. Ícones e imagens

- Ícones em SVG, traço de 1,5 px, 20 e 24 px, cantos arredondados (um só conjunto).
- Capas de cursos em 16:9. Se não houver capa, mostra-se uma capa gerada com a cor e a inicial do curso.
- Imagens com `alt`; as decorativas, com `alt=""`.
