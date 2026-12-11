# Páginas

Cada página descreve **o que mostra e onde**, os **estados** e os **dados (props)** que recebe do back-end através do Inertia. Os props são propostas, em TypeScript, e ajustam-se às issues do back-end (indicadas entre parênteses). Cores, fontes e medidas estão em [identidade.md](identidade.md); navegação e componentes globais em [README.md](README.md).

**Convenções.** `Paginated<T>` é `{ data: T[]; currentPage: number; lastPage: number; total: number }`. Datas em ISO 8601. Durações e posições em **segundos**. Erros de validação chegam em `errors` (padrão do Inertia).

## Props partilhados (todas as páginas autenticadas)

```ts
type Shared = {
  auth: { user: { id: number; name: string; email: string; role: 'admin' | 'student' } };
  flash: { success?: string; error?: string; sessionRevoked?: boolean };
  theme: 'system' | 'light' | 'dark';
};
type Status = 'not_started' | 'in_progress' | 'done';
type CourseCard = {
  id: number; slug: string; title: string; summary: string;
  coverUrl: string | null; lessonsCount: number; durationSeconds: number;
  progressPercent: number; // 0 a 100
};
```

`sessionRevoked` mostra o aviso de que esta sessão foi terminada por um terceiro login (#15).

---

## Páginas públicas

Layout sem coluna de navegação: um cartão central de 400 px sobre o fundo, com o nome e a fita no topo. No telemóvel ocupa a largura toda.

### Entrar (#14)
- Campos: email, palavra-passe (com «mostrar»), botão **Entrar**, ligação «Esqueci a palavra-passe».
- Se `registrationOpen`, mostra «Criar conta».
- Erro: mensagem única «Email ou palavra-passe incorrectos» (não revela se o email existe). Conta inactiva: «Esta conta está desactivada. Fala com o administrador.»
- Props: `{ registrationOpen: boolean; status?: string }`.

### Criar conta (#17)
Só existe com a chave ligada; senão responde 404. Campos: nome, email, palavra-passe, confirmação. Props: `{}`.

### Recuperar e redefinir palavra-passe (#20)
- Recuperar: campo de email e confirmação neutra («Se o email existir, enviámos instruções»). Props: `{ status?: string }`.
- Redefinir: nova palavra-passe e confirmação. Props: `{ token: string; email: string }`.

---

## Área do aluno

Layout com a coluna à esquerda; conteúdo à direita, largura máxima de 1200 px, 24 px de margem.

### Início (#29, #30, #35)
Disposição, de cima para baixo:

1. **Saudação** em Display («Boa tarde, Marcílio») com a data por baixo.
2. **Faixa principal em duas colunas:**
   - **Esquerda (cerca de 2/3): cartão «Continuar»**, o maior elemento da página: miniatura da aula com a **fita** no canto, título da aula, curso e módulo, barra de progresso com o tempo («Parei aos 12:40 de 28:10») e botão **Continuar**. Sem aula iniciada: cartão «Começa um curso» com ligação ao catálogo.
   - **Direita (cerca de 1/3): streak**, com o número grande, os 7 pontos da semana e, por baixo, os dias de descanso disponíveis. O texto segue o tom de [identidade.md](identidade.md) §6.
3. **Grelha de actividade** (largura toda): o ano em quadriculado, com legenda «menos – mais» e totais («126 aulas · 94 horas neste ano»).
4. **Em curso:** fila horizontal de cartões de curso com progresso.
5. **Para praticar:** desafios por fazer (até 3) e os últimos projectos.
6. **Notas recentes** (até 3), cada uma com o tempo ao lado e ligação para a aula.

Estados: esqueletos enquanto carrega; sem actividade, a grelha mostra o quadriculado vazio e uma frase de convite.

```ts
type Home = {
  continueWatching: null | {
    lesson: { id: number; title: string; thumbnailUrl: string | null };
    course: { slug: string; title: string };
    moduleTitle: string;
    positionSeconds: number; durationSeconds: number;
  };
  streak: { current: number; best: number; restDaysLeft: number; todayDone: boolean; weekDays: boolean[] /* 7, seg a dom */ };
  activity: { date: string; minutes: number }[]; // 365 dias; dias sem estudo têm minutes = 0
  inProgress: CourseCard[];
  pendingChallenges: { id: number; title: string; courseTitle: string }[];
  recentProjects: { id: number; title: string; coverUrl: string | null }[];
  recentNotes: { id: number; lessonId: number; lessonTitle: string; second: number; text: string }[];
};
```

### Cursos (#30)
- Topo: título «Cursos» e **campo de pesquisa** à direita.
- Grelha de cartões (3 colunas no computador, 2 no tablet, 1 no telemóvel); filtro «Todos / Em curso / Concluídos».
- Sem resultados: estado vazio com sugestão de limpar a pesquisa.
- Props: `{ courses: Paginated<CourseCard>; filters: { q: string; state: 'all' | 'in_progress' | 'done' } }`.

### Curso (#23, #29)
Duas colunas no computador:
- **Esquerda:** capa larga, título, descrição, botão **Continuar** (ou **Começar**) com a fita na aula certa.
- **Direita:** a lista de **módulos** em acordeão; cada aula é uma linha com estado (círculo vazio, meio, visto), título, duração. A aula actual tem a fita.
- Topo: progresso total em anel.

```ts
type CoursePage = {
  course: CourseCard & { description: string; modules: {
    id: number; title: string; lessons: { id: number; title: string; durationSeconds: number; status: Status }[];
  }[] };
  nextLessonId: number | null;
};
```

### Aula (#23, #28, #29, #32, #33, #34)
A página mais importante. No computador, a coluna de navegação recolhe-se.

```
┌ migalhas: Curso › Módulo › Aula ───────────────────────────────┐
│ ┌────────────────────────────────┐ ┌─────────────────────────┐ │
│ │                                │ │ Assistente │Notas│Legenda│Recursos │
│ │          VÍDEO                 │ │ ─────────────────────── │ │
│ │                                │ │  conversa               │ │
│ ├────────────────────────────────┤ │                         │ │
│ │ linha do tempo viva + controlos│ │  [ pergunta…        ➤ ] │ │
│ └────────────────────────────────┘ └─────────────────────────┘ │
│ Título da aula · descrição · [‹ Anterior] [Concluir] [Seguinte ›] │
└─────────────────────────────────────────────────────────────────┘
```

- **Vídeo** à esquerda, 16:9, ocupando toda a largura que sobra. **Painel lateral** à direita com 360 a 420 px, que o aluno pode redimensionar ou recolher (atalho `\`). Recolhido, o vídeo ocupa tudo.
- **Índice do curso** numa gaveta à esquerda, aberta por um botão («Aulas») ou pela tecla `C`.
- No tablet e telemóvel, o painel passa para **baixo do vídeo**, em separadores.
- **Cabeçalho da aula:** título, descrição, botões **Anterior**, **Marcar como concluída**, **Seguinte**.

**Leitor de vídeo (requisitos)**
- Controlos: reproduzir/pausar, retroceder e avançar 10 s, volume, **velocidade** (0,5× a 2×), **qualidade** (automática ou escolhida), **legendas** (ligar, tamanho), ecrã inteiro.
- **Atalhos:** `Espaço` ou `K` reproduz; `J` / `L` ± 10 s; `←` / `→` ± 5 s; `↑` / `↓` volume; `M` silêncio; `C` índice; `T` legendas; `F` ecrã inteiro; `N` cria nota no segundo actual; `A` foca o campo do assistente; `<` e `>` velocidade. Lista visível com `?`.
- **Linha do tempo viva** (ver [identidade.md](identidade.md) §4) com as marcas de notas e perguntas.
- Tudo operável pelo teclado, com foco visível, rótulos e contraste AA.
- Ao abrir, retoma na posição guardada, com um aviso de 3 s («Retomaste aos 12:40 · Começar do início»).
- Estados: a carregar, sem ligação («Sem ligação. A tentar de novo…»), link expirado (renova sozinho; se falhar, botão «Recarregar»).

**Painel lateral, separadores**

| Separador | Conteúdo |
| --- | --- |
| **Assistente** (primeiro) | Conversa. O campo mostra «Pergunta sobre este momento · 12:40». As respostas têm **referências clicáveis** («aos 08:15») que levam ao instante. Contador discreto do limite («12 perguntas hoje»). Esgotado: aviso a dizer quando volta. Erro do fornecedor: mensagem a dizer para tentar mais tarde |
| **Notas** | Campo no topo («Nota aos 12:40», `Ctrl+Enter` guarda). Lista com o tempo, o texto e acções de editar e apagar. Clicar no tempo salta para lá |
| **Legenda** | Transcrição segmentada; o segmento actual realça-se e segue o vídeo; clicar salta |
| **Recursos** | Ligações e ficheiros da aula, se houver |

```ts
type LessonPage = {
  lesson: {
    id: number; title: string; description: string;
    durationSeconds: number; positionSeconds: number; status: Status;
    course: { slug: string; title: string }; moduleTitle: string;
    previousLessonId: number | null; nextLessonId: number | null;
  };
  playback: { playlistUrl: string; expiresAt: string };
  captions: { lang: string; label: string; url: string }[];
  transcript: { start: number; end: number; text: string }[];
  outline: CoursePage['course']['modules'];
  notes: { id: number; second: number; text: string; createdAt: string }[];
  assistant: { remaining: number; limit: number; resetsAt: string };
  resources: { label: string; url: string }[];
};
// Pergunta ao assistente (pedido à parte): POST { question: string; second: number }
// Resposta: { answer: string; references: { second: number; label: string }[] }
```

Posição e conclusão enviam-se à parte, em intervalos, para não pesar na base de dados (#29).

### Notas (#34)
Lista de todas as notas, agrupadas por curso e aula, com pesquisa. Cada nota: tempo (em fonte mono), texto, aula, ligação «Ir ao momento». Props: `{ notes: Paginated<{ id: number; second: number; text: string; lessonId: number; lessonTitle: string; courseTitle: string; createdAt: string }>; filters: { q: string } }`.

### Jornada (#36)
- Topo: três números (horas, aulas, cursos concluídos) e a **grelha de actividade** do ano.
- Abaixo, uma **linha do tempo vertical** (mais recente primeiro): aulas vistas e cursos concluídos, agrupados por mês. Com marcos do streak assinalados.
- Props: `{ summary: { hours: number; lessons: number; courses: number }; activity: Home['activity']; timeline: Paginated<{ date: string; kind: 'lesson' | 'course' | 'milestone'; title: string; courseTitle?: string }> }`.

### Desafios e Desafio (#37)
- Lista: cartões com título, curso, estado (por fazer / feito) e filtro.
- Detalhe: enunciado em Markdown (com blocos de código com a fonte mono e botão de copiar), anexos para descarregar e o botão **Marcar como feito**. Não há correcção automática; a página não mostra nota.
- Props: `{ challenges: { id: number; title: string; courseTitle: string; done: boolean }[] }` e `{ challenge: { id: number; title: string; bodyHtml: string; attachments: { label: string; url: string }[]; done: boolean } }`.

### Projectos e Projecto (#38)
- Lista: grelha de cartões com capa, título e até 3 ícones de ligações.
- Detalhe: capa larga, título, descrição (Markdown, estilo README) e uma **barra de ligações** com ícone e etiqueta.
- Props: `{ projects: { id: number; title: string; coverUrl: string | null; links: { label: string; icon: string | null }[] }[] }` e `{ project: { id: number; title: string; coverUrl: string | null; descriptionHtml: string; links: { label: string; url: string; icon: string | null }[] } }`.

### Perfil (#21)
Três blocos: **Dados** (nome, email), **Palavra-passe** (actual, nova, confirmação) e **Aparência** (claro, escuro, sistema). Sessões activas, se o back-end as expuser: lista dos dois dispositivos e botão «Terminar». Props: `{ user: { name: string; email: string }; sessions?: { current: boolean; device: string; lastActivity: string }[] }`.

---

## Administração

Mesmo layout, com um separador no topo da coluna: **Administração**. O admin também vê a área do aluno. Sempre no computador; o telemóvel é opcional (pergunta em aberto).

### Painel
Quatro números (alunos activos, cursos publicados, vídeos a processar, falhas) e uma lista «Atenção» (processamentos falhados, envios por concluir). Mostra o estado da **chave de registo** (ligada ou desligada) com ligação às Definições. Props: `{ counts: { students: number; courses: number; processing: number; failed: number }; attention: { kind: 'processing_failed' | 'upload_incomplete'; title: string; url: string }[]; registrationOpen: boolean }`.

### Alunos (#19)
Tabela com nome, email, estado (activo ou não), último acesso e acções (editar, desactivar). Pesquisa e paginação. Formulário de criar e editar numa página própria. Desactivar pede confirmação e informa que termina as sessões. Props: `{ students: Paginated<{ id: number; name: string; email: string; active: boolean; lastSeenAt: string | null }>; filters: { q: string } }`.

### Cursos (gestão) e Aula (gestão) (#23)
- Página do curso: dados (título, resumo, capa, publicado ou rascunho) e a **árvore de módulos e aulas**, com arrastar para reordenar.
- Página da aula: título, descrição, legendas e o **envio de vídeo**.
- Props da árvore: como `CoursePage`, mais `published: boolean`.

### Envio de vídeo (#25, #26, #27)
- Zona para largar o ficheiro e botão «Escolher ficheiro».
- **Barra de envio por partes** com «Parte 12 de 40», velocidade e botões **Pausar** e **Retomar**; se a ligação cair, o envio continua do ponto onde ficou, com a mensagem «Sem ligação. Retomamos sozinhos».
- Depois do envio, o estado do **processamento**: na fila → a processar (resoluções) → pronto → falhou (com «Tentar de novo»).
- Props: `{ upload: null | { id: number; status: 'uploading' | 'paused' | 'processing' | 'ready' | 'failed'; partsDone: number; partsTotal: number; error?: string } }`.

### Desafios e Projectos (gestão) (#37, #38)
Lista e formulário; o editor de Markdown tem pré-visualização ao lado. O projecto inclui o carregamento da capa e a lista editável de ligações (etiqueta e URL; o ícone é obtido automaticamente).

### Definições, zona de perigo (#16, #18)
- Cartão normal para outras definições, e, no fundo, uma **zona de perigo** com contorno em `perigo`.
- **Chave de registo:** interruptor e frase clara do efeito: «Quando ligada, qualquer pessoa com o endereço pode criar uma conta.»
- Alterar pede confirmação num diálogo que obriga a escrever uma palavra (por exemplo, «registo»).
- Props: `{ registrationOpen: boolean }`.

---

## Estados comuns a todas as páginas

| Estado | Comportamento |
| --- | --- |
| A carregar | Esqueletos com a forma final; nada de rodas centrais |
| Vazio | Frase curta, uma acção, e o quadriculado discreto |
| Erro de página | Mensagem humana e «Tentar de novo»; 404 e 403 com ligação para o Início |
| Erro de formulário | Mensagem por campo, em `perigo`, com ícone, associada ao campo (`aria-describedby`) |
| Sem ligação | Faixa discreta no topo; as acções que dependem de rede ficam desactivadas |
| Sessão terminada | Aviso no topo da página seguinte e redirecção para Entrar se a sessão já não existir |
