# Drafts de post pra LinkedIn — RTS

Alinhado com a direção do Marcos + Drysius:

> **Eixo central:** trazer TypeScript pra nível de máquina. Linguagem de
> sistema com sintaxe de TS — acesso a memória, threads reais, atomics,
> ponteiros, ABI tipado. Sem motor, sem VM, sem JIT.
> **Tom:** sem métricas detalhadas. Falar que é rápido sem provar com
> tabela.
> **Estado:** projeto no início.
> **Objetivo:** despertar curiosidade. Fazer a pessoa querer **testar**
> o projeto. Contribuição vem natural depois que ela mexer e gostar.
> Nada de "procuramos gente" — show, don't tell.

---

## Versão A — Curiosidade + chamada pra testar (alternativa, hook no Money)

Eai galera 👋

Eu e o @Daniel Oliveira de Carvalho estamos começando um projeto novo
e queríamos mostrar pra vocês.

Chama **RTS** — é um compilador que pega seu TypeScript e cospe um
binário nativo direto. Sem V8, sem Node, sem runtime.

Pra dar uma ideia do que ele já faz, olha esse trecho:

```ts
class Money {
  cents: number;
  constructor(cents: number) { this.cents = cents; }
  add(o: Money): Money { return new Money(this.cents + o.cents); }
  sub(o: Money): Money { return new Money(this.cents - o.cents); }
  mul(k: number): Money { return new Money(this.cents * k); }
}

const preco = new Money(1990);   // R$ 19,90
const frete = new Money(550);    // R$  5,50
const total = preco + frete;     // R$ 25,40
const triplo = preco * 3;        // R$ 59,70
```

Isso compila. (E sim @Vinicius Nunes Martins, depois de anos te
ouvindo reclamar — TS finalmente tem sobrecarga de operador 😉.) O `+`
e o `*` em classe são resolvidos em compile time, estilo Rust: quando
a classe define `add`/`sub`/`mul`/`eq`, o compilador reescreve `a + b`
pra `a.add(b)` direto no codegen. Sem reflection, sem dispatch
dinâmico. Vira assembly nativo.

A ideia maior do projeto é simples: e se TypeScript fosse uma
linguagem de sistema?

Não JS dentro de uma máquina virtual. JS _virando_ a máquina.

Você ganha acesso a threads de verdade, atomics, buffers, ponteiros —
o tipo de primitivo que sempre foi exclusivo de C ou Rust. E nos
primeiros testes já está bem mais rápido que rodar em Node ou Bun,
porque não tem nada entre o seu código e o processador.

Tá no começo. Tem buraco. Tem decisão pra tomar. Mas a direção é
clara, e tem coisa nova surgindo toda semana.

Pra dar uma ideia honesta do estado: a gente roda cada feature contra
Bun e Node lado a lado, em fixtures TS reais. Hoje **28% dos fixtures
de paridade JS passam** (87 de 309). Os outros 222 são exatamente o
tipo de issue concreta que tem pra fechar.

Se você curte mexer em compilador, escrever Rust de sistema, ou só
ficou curioso pra ver TS gerando assembly direto — clona, roda um
exemplo, abre uma issue, manda um PR. Open source, MIT, e quem chegar
agora pega o projeto ainda quente.

```bash
git clone https://github.com/UrubuCode/rts
cargo build --release
./target/release/rts run examples/console.{ts,js}
```

👉 github.com/UrubuCode/rts

#TypeScript #Rust #OpenSource #Compilers

---

## Versão B — Tom técnico (recomendada)

Eai galera 👋

Eu e o @Daniel Oliveira de Carvalho estamos começando um projeto novo
e queríamos mostrar pra vocês.

Chama **RTS** — é um compilador que pega seu TypeScript e cospe um
binário nativo direto. Sem V8, sem JIT, sem máquina virtual.

Cranelift gerando assembly direto a partir do AST do seu .{ts,js}. Runtime
escrito em Rust puro — sem libuv, sem OpenSSL. HTTPS embarca rustls
direto no binário.

Pra dar uma ideia do que ele já faz hoje, esse é um dos passes que
mais animou a gente. Você escreve TS sequencial assim:

```ts
const arr = [1, 2, 3, 4, 5, 6, 7, 8];
let sum = 0;
for (const x of arr) sum = sum + x;
```

Antes do codegen baixar IR, um pass do compilador olha esse loop,
percebe que é um acumulador associativo puro, e reescreve pra:

```ts
sum = parallel.reduce(arr, 0, __par_reduce_0);
```

`parallel.*` é rayon por baixo. Você escreveu TS sequencial. Recebeu
todos os núcleos da máquina. Sem mencionar thread em lugar nenhum.

A hipótese maior do projeto é simples: **TypeScript pode ser
linguagem de sistema, no nível do C ou do Rust, mantendo a sintaxe
que todo mundo já conhece.**

Não JS dentro de uma máquina virtual. JS virando a máquina.

O runtime expõe primitivos que nenhum runtime JS expõe: threads reais
sobre `std::thread`, atomics, mutex, ponteiros, buffers raw, ABI
tipado sem boxing (i64/f64 em bits nativos, strings como `(ptr, len)`,
handles `u64`).

Pipeline atual:

```
TS/JS → SWC → AST → HIR → MIR → Cranelift → JIT (rts run)
                                          → AOT (rts compile)

passes do MIR: fold · CSE · FMA fusion · DCE · inline em fixed-point
```

Tá no início. Tem feature do JS faltando, decisão de arquitetura em
aberto, bug pra caçar. A gente valida paridade rodando cada fixture
contra Bun e Node lado a lado — hoje **87 de 309 fixtures passam
(28%)**. Os outros 222 são o backlog público.

Quem curte compilers, vai gostar de ler o IR. Quem curte Rust de
sistema, vai gostar do runtime. Quem curte TS, vai gostar de ver até
onde dá pra ir sem trocar de linguagem.

```bash
git clone https://github.com/UrubuCode/rts && cd rts
cargo build --release
./target/release/rts ir examples/console.{ts,js}   # vê o IR Cranelift gerado
```

Esse aqui é o primeiro passo público do RTS, e a gente agradece muito
quem ajudar a compartilhar — todo eco conta nessa fase inicial. 🙏

PS: @Vinicius Nunes Martins, depois de anos te ouvindo reclamar que
TS/JS não tem sobrecarga de operador — agora tem. Define `add`/`sub`/
`mul`/`eq` na sua classe e o `+` no call site vira chamada estática
no codegen. Sem reflection, sem dispatch dinâmico. Vira assembly
nativo 😉

Open source, MIT.

👉 github.com/UrubuCode/rts

#TypeScript #Rust #Cranelift #Compilers #SystemsProgramming

---

## Versão C — Curtíssima e provocadora

TypeScript compilado direto pra binário nativo. Sem V8, sem Node, sem JIT.

Você escreve isto:

```ts
let sum = 0;
for (const x of arr) sum = sum + x;
```

E o compilador detecta o padrão, e silenciosamente reescreve pra
rodar em todos os núcleos da sua máquina. Você não escreveu thread.
Ele achou.

Isso é **RTS** — um projeto que estamos começando eu e o
@Daniel Oliveira de Carvalho: TS virando linguagem de sistema, com
runtime em Rust puro e acesso a threads, atomics e buffers reais.

No começo. Tem buraco. Mas dá pra clonar, rodar e mexer hoje.

```bash
git clone https://github.com/UrubuCode/rts
cargo build --release && ./target/release/rts run examples/console.{ts,js}
```

Open source, MIT.

👉 github.com/UrubuCode/rts

#TypeScript #Rust #OpenSource

---

## Por que essa pegada funciona (inbound > convite)

Recrutamento ativo ("procuramos gente pra X, Y, Z") soa profissional
mas baixa a magia. A pessoa lê e pensa "ah, é uma vaga". Já curiosidade
funciona ao contrário — você mostra algo concreto e _intrigante_, e a
pessoa pensa "espera, isso é possível?" e baixa pra ver.

**Padrão usado:**

1. **Snippet de código** — TS comum, conhecido, baixa barreira
2. **Twist técnico** — "o compilador detecta isso e faz aquilo"
   (gera "ué, sério?")
3. **Nome do projeto + ideia maior** — RTS, TS como sistema
4. **Diferencial concreto** — acesso a primitivos baixo nível
5. **Estado honesto** — "no começo, tem buraco"
6. **Snippet pra rodar** — 3 linhas de shell, dá pra colar e testar
7. **Link no fim**

O snippet final é o que importa. Quando você termina com
`git clone && cargo build && rts run`, a pessoa já se vê rodando.
Isso passa da curiosidade pro "deixa eu testar agora". Daí a
contribuição surge sozinha — quem mexe num projeto novo e gosta,
inevitavelmente abre uma issue ou comenta.

---

## Sugestões de publicação

**Recomendação:** publicar a **Versão B**. Tom técnico, snippet do
silent parallelism como hook, fecha com PS pro @Vinicius Nunes Martins
sobre sobrecarga de operador (gancho final que provoca comentário).

- **Horário (BR):** terça a quinta, 9h–11h ou 17h–19h
- **Imagem:** logo do urubu de óculos OU screenshot do terminal
  mostrando `rts ir` ou `rts compile` rodando. Post com mídia tem
  mais alcance.
- **Link no primeiro comentário** — não no corpo. LinkedIn penaliza
  link externo no body.
- **Comentário-âncora:** o autor responde o próprio post com algo
  tipo: "Pra quem clonar, o `rts ir file.{ts,js}` mostra o IR Cranelift
  gerado — bom pra ver o que o compilador está fazendo embaixo."
  Isso reforça que dá pra mexer.
- **Não usar "vagas", "procuramos", "contribuidores"** no corpo.
  O convite tem que ser implícito.
- **Follow-up em 2 semanas:** "olha o que mudou desde o anúncio".
  Mostra evolução = prova que o projeto está vivo = mais gente entra.
