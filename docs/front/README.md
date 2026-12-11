# Especificação do front-end

Versão inicial, escrita antes de o back-end existir. Os **props** das páginas são propostas e ajustam-se ao que o back-end entregar. O resto (estrutura, navegação, identidade) deve ser seguido pelo design e discutido se houver razão para mudar.

| Documento | Conteúdo |
| --- | --- |
| Este | Contexto, público, princípios, navegação, componentes globais |
| [identidade.md](identidade.md) | Cores, tipografia, espaçamento, movimento, tema claro e escuro |
| [paginas.md](paginas.md) | Cada página: o que mostra, onde, estados e os dados que recebe |
| [pedidos-de-alteracao.md](pedidos-de-alteracao.md) | Manual para pedir alterações ao design (Stitch), por rondas, com pedidos prontos a colar |

## 1. O que é o iutuu

Uma plataforma de **vídeo-aulas de programação para um grupo fechado**. Organiza o conteúdo por **cursos → módulos → aulas** e acrescenta o que falta às plataformas de vídeo habituais:

- um **assistente de IA por aula**, que conhece a legenda e o minuto em que o aluno está, para tirar dúvidas pontuais sem explicar o contexto todo;
- **notas ligadas ao segundo exacto** do vídeo;
- **progresso, streak e grelha de actividade** para motivar a estudar todos os dias;
- **desafios** e **projectos** para praticar.

O nome é provisório. Não há registo público: só o administrador cria contas, a não ser que ligue a «chave de registo» (ver [ADR 0005](../adr/0005-contas-e-sessoes.md)). Cada conta tem no máximo **duas sessões** activas.

O texto da interface é em **português** (Angola), tratamento por «tu».

### Quem usa

| Perfil | Quer | Contexto |
| --- | --- | --- |
| **Aluno** | Estudar, retomar onde parou, tirar dúvidas, ver que está a avançar | Muitas vezes no telemóvel e com dados móveis limitados, mas o estudo a sério acontece no computador |
| **Administrador** | Criar cursos, enviar vídeos grandes, gerir alunos | No computador, com ligações por vezes fracas; precisa de ver o estado de cada envio |

## 2. Princípios

1. **O vídeo é o centro.** Tudo o resto serve a aula e não a compete.
2. **Retomar em um clique.** Ao entrar, a última aula está pronta a continuar.
3. **Original, não imitado.** Aprendemos com o que funciona noutras plataformas, mas a identidade e a estrutura são nossas (ver §6).
4. **Computador primeiro**, com o telemóvel plenamente utilizável (§5).
5. **Motivar sem pressionar.** Streak com perdão, tom de celebração e nunca de culpa.
6. **Acessível por defeito:** teclado, foco visível, contraste AA, legendas.
7. **Leve:** poucas imagens, vídeo só quando se carrega em reproduzir, sem animações que gastem bateria ou dados.

## 3. Estrutura e navegação

**Coluna de navegação à esquerda** (em vez de uma barra no topo): estreita, só com ícones, e expande com o rótulo ao passar o rato ou ao focar. Liberta a altura do ecrã para o vídeo.

| Item | Para quem | Destino |
| --- | --- | --- |
| Início | Aluno | Continuar a assistir, streak, grelha |
| Cursos | Aluno | Catálogo e pesquisa |
| Notas | Aluno | Todas as notas |
| Jornada | Aluno | Histórico e estatísticas |
| Desafios | Aluno | Lista de desafios |
| Projectos | Aluno | Lista de projectos |
| Administração | Admin | Painel, alunos, cursos, definições |
| Conta | Todos | Perfil, tema, sair (fim da coluna, junto ao avatar) |

- No **telemóvel**, a coluna passa a **barra inferior** com Início, Cursos, Notas e «Mais» (Jornada, Desafios, Projectos, Conta).
- Em **páginas de aula**, a coluna recolhe-se por defeito para dar espaço ao vídeo.
- A **pesquisa** é aberta com `/` ou `Ctrl+K`, de qualquer página: cursos, aulas e notas.
- Migalhas de pão (curso › módulo › aula) por cima do conteúdo, não na navegação.

### Mapa de páginas

```
Público:      Entrar · Criar conta (só com chave ligada) · Recuperar palavra-passe · Redefinir
Aluno:        Início · Cursos · Curso · Aula · Notas · Jornada · Desafios · Desafio · Projectos · Projecto · Perfil
Administrador: Painel · Alunos · Cursos (gestão) · Aula (gestão e envio de vídeo) · Desafios · Projectos · Definições
```

## 4. Componentes globais

- **Cartão de curso** (capa, título, nº de aulas, duração, barra de progresso).
- **Cartão «continuar»**, com a **fita** (marcador) a indicar o ponto onde parou.
- **Barra de progresso** (curso, módulo e aula) e **anel** de percentagem.
- **Leitor de vídeo** (§ da aula em [paginas.md](paginas.md)).
- **Grelha de actividade** (ver [identidade.md](identidade.md)).
- **Notificações breves** (toast) e **avisos na página** (sessão terminada, limite do assistente atingido).
- **Estados vazios** com uma acção clara; **esqueletos** em vez de rodas a girar; **erro** com «tentar de novo».
- **Aviso de sessão terminada:** quem entra num terceiro dispositivo faz sair o mais antigo. A página seguinte da pessoa afectada mostra uma mensagem a explicar o que aconteceu ([ADR 0005](../adr/0005-contas-e-sessoes.md)).

## 5. Ecrãs e responsividade

Computador primeiro. Três pontos de quebra:

| Largura | Nome | Comportamento |
| --- | --- | --- |
| ≥ 1280 px | Computador | Coluna à esquerda, conteúdo até 1200 px; aula com vídeo + painel lateral |
| 768 a 1279 px | Tablet | Coluna só com ícones; painel da aula por baixo do vídeo, em separadores |
| < 768 px | Telemóvel | Barra inferior; aula com vídeo no topo e painel por baixo em separadores; gavetas em vez de colunas |

Alvos de toque de pelo menos 44 px. O designer entrega os três tamanhos para as páginas de **Início, Curso, Aula** e **Entrar**; para as restantes bastam computador e telemóvel.

## 6. Pesquisa e inspiração

Estudámos padrões que funcionam, para perceber o que manter e o que fazer de outra forma. Não copiamos o desenho de nenhuma plataforma.

| O que vimos | Fonte | O que fazemos |
| --- | --- | --- |
| O painel ao lado do vídeo com transcrição e resumo, que se pode esconder | [DataCamp](https://support.datacamp.com/hc/en-us/articles/38381206241175-What-is-the-side-panel-in-Video-lessons) | Painel lateral com **Assistente** em primeiro, mais Notas, Legenda e Recursos, e recolhível |
| Streaks geram ansiedade se reiniciam a zero; ajudam o perdão (dias de descanso, margem de horas), o fuso do utilizador e celebrar marcos | [Smashing Magazine](https://smashingmagazine.com/2026/02/designing-streak-system-ux-psychology/) | Streak com **dias de descanso**, fuso do aluno, tom positivo, marcos 7/30/100/365 |
| Leitores de vídeo acessíveis: teclado, foco visível, rótulos claros e contraste | [W3C WAI](https://www.w3.org/WAI/media/av/player) | Requisitos obrigatórios do nosso leitor (§ Aula) |

**O que é só nosso** (a manter):

- **Estética de caderno de estudo:** papel e tinta, linhas finas em vez de sombras, grelha quadriculada na actividade.
- **Linha do tempo viva:** a barra do vídeo mostra marcas das notas e das perguntas feitas ao assistente, e um clique leva a esse ponto.
- **A fita:** um marcador de livro indica sempre «onde ficaste», em Início, no Curso e na Aula.
- **Azul-tinta e azul vivo**, na proporção 60-30-10 (ver [identidade.md](identidade.md)), com o âmbar reservado à actividade (grelha e streak).

## 7. Perguntas em aberto

1. **Nome e logótipo:** o designer propõe a partir de «iutuu» (provisório).
2. **Streak:** quantos dias de descanso por semana ou mês? Qual o fuso (o do aluno)? Isto liga-se à issue de streak.
3. **Admin no telemóvel:** precisa de existir ou basta computador?
4. **Capas dos cursos:** enviadas pelo admin, ou geradas a partir de uma cor e do título?
5. **Idiomas:** só português, por agora.

## 8. O que o designer entrega

- Biblioteca de componentes (claro e escuro) com todos os estados: normal, hover, foco, activo, desactivado, erro, carregamento, vazio.
- As páginas do §3 nos tamanhos do §5.
- Protótipo clicável do fluxo **entrar → início → continuar aula → fazer pergunta ao assistente → criar nota**.
- Ícones e ilustrações em SVG; fontes só as de [identidade.md](identidade.md) (ou alternativas justificadas), com licença livre.

## 9. Histórico de alterações

Cada alteração da especificação entra aqui, para o designer saber o que mudou desde a última entrega.

| Data | Alteração | Onde actualizar |
| --- | --- | --- |
| 2026-12-11 | Versão inicial | Tudo |
| 2026-12-11 | **Azul-tinta (30%)** acrescentado; no tema escuro, `superficie`, `linha` e `linha-forte` mudam para tons de azul. O âmbar mantém-se como destaque | Biblioteca de cores; coluna de navegação; cartão «Continuar»; área do leitor; cartões e painéis do tema escuro || 2026-12-11 | **O azul passa a ser a cor de acção.** Novo `primario` (azul vivo): botões, barras e anéis de progresso, ligações, foco, fita, emblemas e ícone activo. O **âmbar só fica na grelha de actividade e nos pontos do streak** (token `ambar`). Saem os tokens `acento`, `acento-texto`, `sobre-acento` e `azul-suave`; entram `primario`, `sobre-primario`, `primario-claro`, `sobre-primario-claro` e `ambar` | Biblioteca de cores; botões; barras de progresso; emblemas; fita; foco; cartão «Continuar» (botão e barra em `primario-claro`) |
| 2026-12-11 | **Primeira versão do Stitch avaliada.** Manual em [pedidos-de-alteracao.md](pedidos-de-alteracao.md). Decisões propostas (a confirmar): grelha de actividade em azul (sem âmbar), neutros quentes com barra lateral azul-tinta, cantos de 16 px e sombra suave, tipografia com Bricolage Grotesque, barra lateral recolhível e pesquisa na barra superior | Ver as rondas 0 a 3 do manual |
