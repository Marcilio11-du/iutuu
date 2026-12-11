# Manual de pedidos de alteração ao design

Como pedir ao Google Stitch (ou a quem desenhar) as alterações à primeira versão do design, de forma repetível. Cada pedido é um bloco **«Pedido»** pronto a colar, seguido do que se verifica no resultado.

Base: a especificação em [README.md](README.md), [identidade.md](identidade.md) e [paginas.md](paginas.md), e a primeira versão do Stitch (20 telas).

## 1. Como usar

1. **Responde às decisões da §3** (ou aceita as recomendadas).
2. **Faz as rondas por ordem.** A Ronda 0 define o sistema e a estrutura que as outras herdam; se saltares, terás de repetir tudo.
3. **Um pedido por tela.** Não misturar uma mudança de sistema com a de uma tela.
4. Depois de cada ronda, **exporta e envia** as capturas (claro, escuro e telemóvel) para avaliação. O resultado é comparado com a lista «Verificar» do pedido.
5. Cada alteração aceite entra no histórico de [README.md](README.md) §9.

**Fora do âmbito agora:** animações e micro-interacções (só na implementação).

## 2. Diagnóstico da primeira versão

Avaliadas em detalhe: Início, Aula, Entrar, Cursos, Painel de administração (claro, escuro e telemóvel no Início). As restantes, em miniatura; seguem o mesmo esqueleto.

### O que está bem (manter)
- **Organização e conteúdo útil**: cada tela mostra o que interessa e nada mais.
- **Aula**: vídeo + painel lateral com Assistente, Notas, Legenda e Recursos; linha do tempo com marcas de notas e perguntas; contexto «legenda até 12:40» no assistente.
- **Curso**: módulos em acordeão com o estado de cada aula; **Notas** e **Desafio** (detalhe) bem resolvidos.
- **Painel de administração**: «Atenção» com as acções a tomar, e a chave de registo à vista.
- Espaços generosos, estados e textos em português com bom tom, fita e linha do tempo viva presentes.

### O que corrigir

| # | Problema | Onde | Prioridade |
| --- | --- | --- | --- |
| 1 | **Telemóvel partido**: a barra lateral de 256 px não recolhe e o conteúdo fica com cerca de 130 px | Todas | Crítica |
| 2 | **Barra lateral fixa e larga**, sem recolher; pesquisa e tema perdidos no fundo | Todas | Alta |
| 3 | **Duas linguagens visuais**: as telas Cursos (admin) e Envio de vídeo (admin) usam fundo quente com barra azul-tinta; as outras, cinza-azulado e branco | Admin vs. resto | Alta |
| 4 | **Parece sério e genérico**: só Inter, cinzas frios, cartões todos iguais. Perdeu-se a tipografia com personalidade e os neutros quentes da spec | Global | Alta |
| 5 | **Capas de curso e de projecto vazias**: um bloco escuro grande com uma linha de código, ou «TS»/«API»/«Git» soltos | Início, Cursos, Projectos | Alta |
| 6 | **Grelha de actividade**: círculos minúsculos, ocupa só 70% da largura e deixa um vazio à direita; a spec pedia quadriculado | Início, Jornada | Média |
| 7 | **Aula**: o título e a descrição ficam apertados numa coluna estreita ao lado dos botões; a barra lateral continua aberta, o vídeo podia ser maior | Aula | Média |
| 8 | **Logótipo genérico**: um livro dentro de um quadrado azul | Global | Média |
| 9 | **Início com informação a mais**: projectos, notas e desafios disputam a atenção abaixo da dobra; os títulos «Para praticar» e «Notas recentes» não alinham | Início | Média |
| 10 | **Entrar**: bom ponto de partida, mas o painel da direita tem muito vazio e o título fica no fundo | Entrar | Baixa |
| 11 | Texto secundário claro demais em alguns cartões (descrições cinzentas) | Aula, Cursos | Baixa |

## 3. Decisões a confirmar

Onde não houver resposta, usa-se a **recomendação**.

| # | Decisão | Opções | Recomendação |
| --- | --- | --- | --- |
| D1 | **Neutros** | A) Cinza-azulado e branco (como está). B) Branco quente e tinta, como na spec e nas telas de administração | **B**, com **barra lateral azul-tinta** em claro e escuro (os 30%). Dá carácter sem pesar |
| D2 | **Grelha de actividade** | A) Azul em 5 níveis. B) Âmbar como na spec | **A**: foi decisão tua tirar o laranja. A spec passa a dizer isto (a actualizar com este PR) |
| D3 | **Forma** | A) Linhas finas (como está). B) Cantos maiores e sombra suave de duas camadas | **B**: cartões com 16 px de raio, controlos com 10 px, sombra suave além do contorno. Mais acolhedor, como em Ovalism |
| D4 | **Tipografia** | A) Só Inter. B) Títulos com personalidade + Inter + mono | **B**: Bricolage Grotesque nos títulos e números grandes, Inter na interface, JetBrains Mono nos tempos e no código |
| D5 | **Logótipo** | Pedir ao Stitch 3 conceitos e escolher | Marcador de livro (a fita) integrado no nome «iutuu» |

## 4. Referências: o que tirar de cada

Não se copia nenhuma, aprende-se com cada uma.

| Referência | O que aproveitar |
| --- | --- |
| **Ovalism** (painel claro) | Cantos grandes, sombra suave, azul vivo em poucos pontos, números grandes em cartões amigáveis, saudação calorosa, pesquisa em pílula |
| **Uxerflow** (tabela) | Barra lateral com **grupos com rótulo**, contadores discretos, cartão no topo (espaço de trabalho), pesquisa com atalho de teclado, barra de acções que aparece ao seleccionar |
| **InfinityPlace** (barra lateral) | **Recolher e expandir**: o mesmo menu em duas larguras, botão redondo no bordo, submenu com linha pontilhada |
| **Rocketseat** (escuro) | **Pesquisa no topo**, contador de sequência visível no topo, semana com os dias marcados num cartão lateral, rótulos de grupo no menu |

## 5. Ronda 0: sistema e estrutura

Fazer primeiro. Afecta todas as telas.

### Pedido 0.1: sistema de design
> Actualiza o sistema de design «iutuu» com estas decisões, aplicando-as a todas as telas:
> **Cores (claro):** fundo `#F7F5EF`, superfície `#FFFFFF`, texto `#14213D`, texto suave `#5B6478`, contornos `#E4DFD3`. **Estrutura azul-tinta** `#14213D` na barra lateral e no cartão «Continuar». **Acção** azul vivo `#2548B8` (botões, progresso, ligações, foco, fita, emblemas). **Escuro:** fundo `#0C1424`, superfície `#14213D`, acção `#8CA7E8`. Sucesso `#2F6B3B`, perigo `#B23A1E`. Sem laranja nem âmbar.
> **Tipografia:** títulos e números grandes em **Bricolage Grotesque** (600–700); interface e texto em **Inter**; tempos, números tabulares e código em **JetBrains Mono**. Escala 12/14/16/18/22/28/36/48.
> **Forma:** cartões com 16 px de raio, controlos com 10 px, etiquetas em pílula; contorno de 1 px e sombra suave de duas camadas (`0 1px 2px` e `0 8px 24px`, a 6% de opacidade). Espaçamento em múltiplos de 4. Ícones em SVG, traço 1,5 px, um só conjunto.
> **Verificar:** só estas cores aparecem; os três tipos de letra estão em uso; todos os pares de texto passam 4,5:1.

### Pedido 0.2: barra lateral recolhível
> Redesenha a barra lateral (todas as telas do aluno e do administrador):
> - **Dois estados:** expandida (248 px) e recolhida (72 px, só ícones, com dica ao passar o rato mostrando o nome e o atalho). Botão redondo de 24 px no bordo para alternar; atalho `[`. O estado fica guardado. Em Aula começa recolhida. Abaixo de 1024 px começa recolhida.
> - **Fundo azul-tinta** (`#14213D`), texto claro. Item activo com fundo azul vivo a 18% e uma barra de 3 px à esquerda.
> - **Topo:** símbolo e nome «iutuu» (recolhida: só o símbolo).
> - **Grupos com rótulo** em frase normal, sem maiúsculas: *Estudar* (Início, Cursos, Notas), *Progresso* (Jornada), *Praticar* (Desafios, Projectos). Contador só onde faz sentido (desafios por fazer).
> - **Administração:** um alternador Aluno/Admin no topo; no modo admin, o grupo *Administração* (Painel, Alunos, Cursos, Desafios, Projectos, Definições).
> - **Fundo:** cartão com avatar, nome e papel, e um menu com Perfil, Aparência (claro, escuro, sistema) e Sair. **Retira** «Pesquisar» e «Alternar tema» do menu.
> **Verificar:** as duas larguras desenhadas; item activo claro; nada de maiúsculas nos rótulos; nenhum item solto no fundo.

### Pedido 0.3: barra superior com pesquisa
> Cria a barra superior (64 px) das telas do aluno e administrador, por cima do conteúdo:
> - **Centro:** campo de pesquisa em pílula, largura máxima 560 px, texto «Procura cursos, aulas e notas», dica `/`. Ao escrever, lista de resultados agrupada por Cursos, Aulas e Notas.
> - **Direita:** indicador da sequência (ícone de marcador e o número, por exemplo «14»), botão claro/escuro, avatar com menu.
> - Em Aula, a barra é a da aula (migalhas, «Aulas», «Atalhos», «Painel»), com um ícone de pesquisa.
> **Verificar:** a pesquisa está sempre no mesmo sítio; o título da página continua no conteúdo.

### Pedido 0.4: telemóvel
> Faz a versão para telemóvel (390 px) de Início, Cursos, Curso, Aula e Entrar:
> - Abaixo de 768 px **não há barra lateral**: barra inferior com Início, Cursos, Notas e «Mais» (abre uma gaveta com Jornada, Desafios, Projectos e Conta). Barra superior só com o símbolo, a pesquisa (ícone) e o avatar.
> - Margens de 16 px, alvos de toque de 44 px, texto corrente de 16 px.
> - **Aula:** vídeo no topo; por baixo, separadores Assistente, Notas, Legenda e Recursos.
> **Verificar:** nenhuma coluna espremida; sem deslocamento horizontal; a barra inferior não tapa conteúdo.

### Pedido 0.5: logótipo
> Propõe 3 conceitos de logótipo para «iutuu»: (a) nome em minúsculas com a fita (marcador de livro) a substituir o ponto do primeiro «i»; (b) símbolo de lombada de caderno com a fita; (c) monograma «iu» com a fita. Entrega em SVG, em azul vivo sobre claro e em claro sobre azul-tinta, nos tamanhos 24, 32 e 96 px.

### Pedido 0.6: capas de curso e projecto
> Desenha o sistema de **capas** (16:9) para cursos e projectos, em vez dos blocos escuros vazios:
> - Bloco de cor plana de uma paleta de 5 tons (azul `#2548B8`, índigo `#3B3F9E`, ciano `#0E7490`, verde-azulado `#0F766E`, ardósia `#334155`), cada curso com o seu tom.
> - Um **glifo grande** da tecnologia (por exemplo «TS», «SQL», `{}`) em Bricolage Grotesque, cortado no canto, e um **fragmento de código** pequeno em JetBrains Mono a 40% de opacidade. Quadriculado discreto de fundo.
> - A fita no canto quando há progresso; emblema «Concluído» em verde.
> - Altura de 140 px nos cartões de 3 colunas (em vez dos 200 px actuais).
> **Verificar:** nenhuma capa é um bloco escuro vazio; os 6 cursos são distinguíveis de relance.

### Pedido 0.7: grelha de actividade
> Redesenha a grelha de actividade: **quadrados** de cantos de 3 px (não círculos), em 7 linhas e 53 colunas que **ocupam toda a largura** do cartão (quadrados proporcionais a essa largura), com etiquetas dos meses por cima e de seg, qua e sex à esquerda. Cinco níveis de azul (do vazio ao pleno), dia de descanso com um traço, hoje com contorno. Legenda «menos – mais» e totais à direita do título. Em telemóvel, os últimos 6 meses.
> **Verificar:** sem vazio à direita; os níveis distinguem-se sem texto; funciona em claro e escuro.

## 6. Ronda 1: telas-chave

### Pedido 1.1: Início
> Refaz o Início com a nova estrutura (Ronda 0):
> 1. Saudação em Bricolage Grotesque («Boa tarde, Marcílio») com uma frase útil por baixo, como «Falta 1 aula para fechar o módulo 3».
> 2. Faixa principal: cartão «Continuar» azul-tinta (miniatura com a fita, título, barra e botão em `primario-claro`) e à direita o cartão da sequência, com o número grande em Bricolage Grotesque e a semana.
> 3. Grelha de actividade (Pedido 0.7).
> 4. «Em curso»: até 3 cartões com as novas capas.
> 5. «Para praticar»: **2** desafios. «Notas recentes»: **2** notas. **Retira** os projectos desta tela (ficam em Projectos).
> Os títulos das duas colunas ficam alinhados pela mesma linha de base.
> **Verificar:** abaixo da grelha há no máximo 3 blocos; a hierarquia é: Continuar, sequência, grelha.

### Pedido 1.2: Aula
> Refaz a Aula:
> - Barra lateral recolhida por defeito. Vídeo a ocupar pelo menos 64% da largura; painel lateral de 380 px.
> - Por baixo do vídeo, **uma linha**: à esquerda título (22 px) e «Módulo 3 · 28:10»; à direita **Anterior**, **Marcar como concluída** e **Seguinte**. A descrição vem a seguir, em largura de até 70 caracteres, com «Mostrar mais».
> - Descrições em `#5B6478` ou mais escuro (contraste 4,5:1).
> - Manter: linha do tempo com marcas, separadores do painel, contexto «legenda até 12:40», campo «Pergunta sobre este momento».
> **Verificar:** o título nunca fica em coluna estreita; o vídeo é o elemento dominante.

### Pedido 1.3: Entrar
> Refina o ecrã Entrar: logótipo novo maior; formulário centrado na vertical; título «Entrar no caderno». À direita (azul-tinta), recompõe os 3 cartões ilustrativos (aula com a fita, pergunta ao assistente, sequência) para preencherem a altura, com o texto «O teu caderno de estudo, sempre pronto.» no topo e não no fundo. Acrescenta a variante com **«Criar conta» escondido** (chave desligada).
> **Verificar:** sem grandes vazios; funciona em telemóvel só com o formulário.

## 7. Ronda 2: restantes telas do aluno

Aplicar a cada uma o sistema da Ronda 0. Pedidos específicos:

- **Cursos:** capas novas; filtros Todos, Em curso, Concluídos mantidos; pesquisa sai daqui (está na barra superior); em desktop 3 colunas.
- **Curso:** manter os módulos; cabeçalho com capa nova; o cartão «A seguir» fica fixo à esquerda ao deslocar.
- **Notas e Jornada:** manter; Jornada usa a nova grelha e a linha do tempo vertical com os marcos em destaque.
- **Desafios e Desafio:** manter; blocos de código em JetBrains Mono com botão «Copiar».
- **Projectos e Projecto:** capas novas; cartão com até 3 ícones de ligações.
- **Perfil:** manter os blocos Dados, Palavra-passe, Aparência e Sessões activas.

**Verificar (todas):** sem laranja; títulos em Bricolage Grotesque; barra lateral e barra superior novas; versão telemóvel.

## 8. Ronda 3: administração

Mesmo sistema. **Unificar com o resto**: as telas Cursos (admin) e Envio de vídeo já têm fundo quente e barra azul-tinta, e passam a ser a referência; as restantes (Painel, Alunos, Desafios e projectos, Definições) são alinhadas com elas.

- **Painel e Alunos:** manter. Alunos com acção em lote ao seleccionar (barra de acções como em Uxerflow).
- **Envio de vídeo:** manter o estado por partes; destacar «Retomar» em caso de falha.
- **Definições:** manter a zona de perigo com contorno de perigo e confirmação escrita.

## 9. Lista de verificação global

- [ ] Nenhum laranja ou âmbar em lado nenhum.
- [ ] Barra lateral azul-tinta, recolhível (248 e 72 px), com grupos; pesquisa na barra superior.
- [ ] Bricolage Grotesque, Inter e JetBrains Mono, e só estas.
- [ ] Capas desenhadas; grelha em quadrados a toda a largura.
- [ ] Telemóvel com barra inferior, sem coluna espremida.
- [ ] Claro e escuro em todas as telas-chave.
- [ ] Todos os estados: vazio, a carregar, erro.
- [ ] Contrastes de texto a 4,5:1 ou mais.
- [ ] Uma só linguagem visual em aluno e administração.
