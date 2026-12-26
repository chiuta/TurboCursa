[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

# **TURBOCURSA**

Versione: 1.20.1 · Ultimo aggiornamento: 2026-11-22

## Che cos'è

TURBOCURSA è un gioco di corse arcade pseudo-3D scritto in Rust in modalità clean-room: motore, grafica, musica e nome originali, senza codice, risorse o marchi di alcun gioco esistente. Tutto ciò che vedi e senti è generato da un seed: alberi, rocce, nuvole, nebulose, aurore e striscioni di Mandelbrot ai checkpoint, più colonna sonora e suono del motore procedurali. La libreria di base non ha dipendenze a runtime.

Diciannove paesaggi generati: foresta, deserto, tramonto, colossali alberi-mondo con la chioma tra le nuvole, mesa rosse stratificate, isole fluttuanti con cascate e un pianeta ad anelli, un lago specchio sotto due lune, una tundra con aurore e neve, un vulcano con vene di lava, pennacchio di fumo frattale e fulmini ricorsivi, un abisso illuminato con coralli e alghe, un cosmo con nebulosa di Julia e strada arcobaleno, una cittadella neon di piramidi di Sierpinski e blocchi di Menger, e una giungla di micelio luminosa. Ogni tappa concatena un paesaggio classico e tre più recenti, in un ordine dato dal seed. Altri sei mondi, possibili e impossibili: un mondo capovolto con una seconda catena montuosa appesa al cielo, un deserto-prisma sotto bande di aurore spettrali, un mondo a orologeria di ingranaggi giganti, un mare di nuvole, un buco nero con un anello di accrescimento deformato dalla lente gravitazionale e un canyon frattale a strati rigati.

## Uso

- Nativo: `cargo run --release --features native --bin turbo` (aggiungi `--versus` per 2 giocatori, `--daily` per la tappa del giorno, `--seed N` per una tappa fissa, `--lang xx` per la lingua).
- Web: `./build_web.sh` produce un solo file offline `dist/turbocursa.html` (comandi touch, selettore di lingua, miglior punteggio). Parametri: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Nuova versione? `turbocursa check-update` chiede ad `api.github.com` (GitHub vede il tuo indirizzo IP) se esiste una versione più recente e mostra il link. Parte solo quando lo digiti, non scarica nulla e richiede il `curl` di sistema. Nient’altro nel gioco usa la rete.
- Comandi: frecce o WASD, Spazio = turbo, Invio = riprova, M = muto. Giocatore 2: WASD + Maiusc sinistro.
- Interfaccia e documentazione: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. Il testo di gioco usa un font a pixel; gli accenti sono disegnati come un segno sopra la lettera.
- Modalità: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (gara contro un rivale al computer), `--versus` (2 giocatori); web: `?mode=NOME`. · `--career` (divisioni, campionati e coppe, con salvataggio)
- Demo: `--demo` fa percorrere a un pilota IA tutte le modalità a tutti i livelli di difficoltà, tappa dopo tappa (l'auto demo è protetta e non consuma carburante; non viene salvato nulla)
- Pausa: `Esc` mette in pausa una tappa in corso (Esc riprende, Invio ricomincia); il gioco va in pausa anche quando la finestra perde il focus. `--calm` (o l'impostazione di movimento ridotto del sistema, nel browser) toglie le scosse dello schermo e addolcisce i lampi; `--help` e `--version` elencano le opzioni.
- Suono e immagine: il suono è stereo ovunque; le sirene di polizia, ambulanza e pompieri e il rotore dell'elicottero suonano in modo diverso. `--hd` (nativo) o il pulsante `HD` / `F2` (browser) attiva un'immagine Full HD nitida: un ingrandimento del rendering 640×400 a 1920×1080, non un rendering 1080p nativo.
- Veicoli speciali: oltre ad ambulanza e pompieri, sulla strada ci sono spazzaneve, carro attrezzi, camion per lavori stradali, spazzatrice, furgone blindato, scuolabus, taxi, camion militare, furgone dei gelati e un trattore lento, ciascuno con aspetto e suono propri. `--res hd|2k|3k|4k|8k` (nativo) o il pulsante `HD` / `F2` (browser) sceglie un ingrandimento nitido dell'immagine fino a 8K.
- I telefoni in orizzontale (2:1 o più larghi) hanno i comandi nelle bande laterali, senza coprire velocità, minimappa e marcia; `?demo` nel browser lascia guidare il pilota da solo tutte le tappe.

## Modalità di gioco

- **Campagna** — Batti il tempo attraverso quattro paesaggi generati; i checkpoint aggiungono tempo.
- **Cronometro** — Niente traffico, il tempo sale: arriva il più in fretta possibile.
- **Infinito** — Giri senza fine: ogni giro è una tappa generata nuova, +25 s.
- **Ora Di Punta** — Traffico triplo; ogni sorpasso regala 0,8 secondi.
- **Caccia Alle Sfere** — Segui scie frattali di sfere; ognuna aggiunge tempo e combo.
- **Slalom A Anelli** — Attraversa gli anelli: ogni passaggio alza il moltiplicatore, un errore costa un secondo.
- **Inversione** — Lo sterzo si inverte per sei secondi ogni quattordici.
- **Buio Totale** — Buio: si vede solo il cono dei fari, il paesaggio è una voce.
- **Zen** — Niente tempo, traffico o incidenti: guidi solo tra paesaggi infiniti.
- **Contro CPU** — Sfida un rivale guidato dal computer sulla stessa tappa, schermo diviso.
- **2 Giocatori** — Due umani, una tappa, schermo diviso: vince chi arriva prima.

## Carriera

Avvia con `--career` (web: `?mode=career`). I progressi si salvano da soli (file `~/.turbocursa_career` in nativo, `localStorage` nel browser).
- **Divisioni** — Bronzo, Argento, Oro, Platino, Diamante. Ogni stagione è un campionato di sei giornate con 12 piloti: i primi tre salgono, gli ultimi tre scendono; il campione del Diamante ottiene un invito alla Coppa del Mondo.
- **Coppe a eliminazione** — Il tuo tempo è confrontato con rivali simulati, più forti quanto più alta è la coppa e la divisione; i più lenti escono a ogni turno (16 → 8 → 4 → finale nella coppa nazionale; fino a 32 → 24 → 16 → 8 → 4 → finale nella Coppa del Mondo).
- **Qualificazioni multiple** — Due possibilità di *ripescaggio* per coppa: se esci, i migliori eliminati corrono di nuovo e i primi due rientrano.
- **La scala** — Raggiungi la finale della **coppa nazionale** per qualificarti alla **coppa continentale**; la sua finale apre la **coppa intercontinentale**; la sua finale, la **Coppa del Mondo**.
- **Ogni paese** — 196 paesi su sei continenti; puoi iscriverti anche alla coppa nazionale di qualsiasi altro paese (coppe all'estero) e conquistare un trofeo per ciascuno nella bacheca.
- **Classifiche** — una classifica mondiale di 300 piloti più te, la classifica delle nazioni, la tabella del campionato e le tue statistiche.

## Auto per paese

Ogni paese ha la sua auto da corsa: una livrea dipinta con i colori nazionali (approssimativi, arte originale) con targa, e un profilo di guida (velocità massima, accelerazione, tenuta, 2-4 cariche turbo). Il profilo è un budget a somma zero: nessun paese ha un'auto migliore in tutto. Si sceglie con `--car RO` (o `--car random`), `?car=RO` sul web, oppure si sfogliano nel Garage della carriera; in carriera si usa in automatico l'auto del tuo paese.

## Difficoltà, veicoli, ostacoli e bonus

- **5 livelli di difficoltà** — Facile, Normale, Difficile, Esperto, Folle: modificano il tempo iniziale e i bonus dei checkpoint (×2,0 … ×1,6), quantità e velocità del traffico, quanti ostacoli e bonus ci sono sulla strada e quanto costa uno scontro. In carriera il livello rende più forti o più deboli anche i rivali simulati.
- **19 classi di veicoli** per la tua auto: auto sportiva, berlina, citycar, camion, autoarticolato (TIR), motorino, motocicletta, trike, tuk-tuk, quad, buggy, monoposto, auto da rally, pick-up, furgone, autobus, trattore, limousine e monster truck. Ognuna mantiene livrea e profilo del paese e aggiunge il proprio compromesso: velocità massima, accelerazione, aderenza, larghezza, resistenza agli urti e cronometro. Le due ruote sono strette, agili e fragili; autobus, trattore e monster truck sono larghi e robusti; la monoposto è la più veloce e la più fragile.
- **Traffico misto**: auto, citycar, camion, autoarticolati, autobus, trattori, moto e trike; più il livello è alto, più veicoli pesanti.
- **Sulla strada**: ostacoli (coni, macchie d'olio, barriere, buche, pozzanghere, fango) e bonus (+4 s, turbo extra, spinta di velocità, scudo, monete, traffico fermo, punteggio ×2). Gli effetti attivi appaiono come barre colorate sotto il cronometro.
- **Schermata di selezione** all'inizio di ogni partita: ← → veicolo, ↑ ↓ difficoltà, Invio per partire, Backspace per tornarci. `--class` / `--level` / `--nopick` (nativo) o `?class=…&level=…` / i due selettori (web) la saltano; in carriera usa le righe *Difficoltà* / *Veicolo* dell'hub.

## Mondo, sistemi e strumenti

- **Meteo e fondi** — 11 meteo (sereno, pioggia, temporale, nebbia, neve, bufera di neve, tempesta di sabbia, grandine, ghiaccio nero, canicola, pioggia di cenere) e 6 fondi (asfalto, lago ghiacciato, distesa di sale, campo di lava, dune, palude) cambiano aderenza, visibilità e aspetto; lasciali su Auto o sceglili (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Giorno e notte** — alba, giorno, tramonto o notte (`--time`, `?time=`), con fari, stelle e grilli.
- **Vita lungo la strada** — ponti, gallerie, viadotti e passi di montagna; passaggi a livello con treni; animali; rampe e pedane turbo; polizia che insegue i centauri della velocità (se ti prendono, sei squalificato).
- **Carburante e danni** — il carburante cala e le stazioni lo rifanno; gli urti danneggiano carrozzeria e motore (meno velocità massima, accelerazione più debole, sterzo più molle) e le stazioni li riparano.
- **Cambio, gomme e assetto** — cambio automatico o manuale (E / Q cambiano marcia, T commuta); gomme strada, pioggia, neve e fuoristrada e quattro assetti (bilanciato, sprint, deportanza, economia): `--tyre`, `--setup`.
- **Rango 0–999 e gioco responsabile** — il rango cresce con l'esperienza e adatta la difficoltà (`--rank N` per forzarlo); si contano i giorni di fila, un promemoria suggerisce una pausa dopo una sessione lunga e un avviso dice quando per oggi basta.
- **Distintivi e collezioni** — 25 distintivi e una collezione di classi, meteo, fondi, momenti del giorno e paesi guidati.
- **Sfida del giorno** — `--daily` / `?daily`: stessa tappa, stesso veicolo e stesse condizioni per tutti, con un breve codice del risultato da confrontare.
- **Fantasma** — la tua corsa migliore su una tappa viene riproposta come fantasma ciano con il distacco (salvato in `~/.turbocursa_ghost_*` o `localStorage`; utile soprattutto con seme fisso o con la tappa del giorno).
- **Rally** — `--rally` / `?mode=rally`: cinque tappe dall'alba alla notte con meteo e fondo variabili; danni, carburante e usura delle gomme restano; i minuti nel parco assistenza si sommano al tempo; la classifica finale è calcolata contro 15 equipaggi simulati.
- **Modalità foto** — P telecamera libera (le frecce la muovono), H mostra o nasconde l'HUD, C salva un PNG (`turbocursa_photo_N.png`; nel browser viene scaricato).
- **Comandi** — tastiera, pulsanti touch, gamepad nel browser (stick o croce direzionale sterzano, RT/A gas, LT/B freno, X turbo, Start invio, Select indietro, LB/RB marce, Y manuale) e sterzo a inclinazione sul telefono (pulsante ⟲).
- **Accessibilità** — filtri per il daltonismo (`--colorblind protan|deutan|tritan|contrast`), aiuti che tengono la curva, ricentrano l'auto e ammorbidiscono i muri (`--assist 1..3`), modalità lenta (`--slow 70` = 70% della velocità massima) e interfaccia grande (`--large`).
- **Suono** — motore procedurale con marce, vento, pioggia, temporale, grandine, sirene, clacson del treno, ghiaccio, bip di carburante basso, motore danneggiato e versi di animali.
- **Progettista di tappe e codici** — `--design` (web: `?mode=design`): scegli seme, modalità, veicolo, livello, meteo, fondo, ora, i quattro paesaggi, quanto è tortuosa e collinosa la strada e quanto è lunga; un grafico mostra il profilo. Ogni tappa ha un breve codice con controllo `TCS1-…`: guidala con `--code CODICE` o `?code=CODICE`; nella versione web premi L per mostrarlo e copiare un link.
- **Città e codice della strada** — ogni tappa attraversa città con viali e strade: facciate, marciapiedi, strisce pedonali, semafori (verde, giallo, rosso), pedoni e limite di velocità. Passare col rosso, superare il limite o non dare la precedenza a un pedone chiama la polizia (in Easy una multa costa tempo); investire un pedone costa tempo e danni.
- **Guidare con responsabilità paga** — fermarsi al rosso, dare la precedenza, rispettare il limite e attraversare una città senza infrazioni fruttano punti, tempo e un moltiplicatore fino a x3 («BUON AUTISTA», «CITTÀ PULITA»); ogni infrazione azzera la serie. Lasciar passare un'ambulanza o un'autopompa con la sirena accesa dà un bonus, ostacolarla è un'infrazione.
- **Code, deviazioni e RadarMap** — alcune tappe hanno una coda: una fila ferma con un corridoio sinuoso da percorrere piano (urtarla è un incidente). Una corsia d'uscita a destra prima della coda porta su una strada libera; il RadarMap nell'HUD (mappa con la direzione in alto) mostra la strada davanti, le città, la coda in rosso, la deviazione in verde, i semafori e il tempo di attraversamento sulla strada principale rispetto all'uscita.
- **Veicoli di soccorso ed elicotteri** — ambulanze e autopompe sorpassano coi lampeggianti accesi; una scena d'incidente (un elicottero che atterra sulla strada mentre ti avvicini, un'ambulanza e un'autopompa) blocca la corsia di destra e lascia libera quella di sinistra; un elicottero di monitoraggio del traffico sorvola città e code.
- **Missioni, campo prove, parcheggi** — carica un pacco o un passeggero e lascialo nella baia prima che scada il tempo; il percorso ha un campo prove (pendenza, anelli di slalom, rampa) e parcheggi annunciati da portali, ognuno con un bonus.
- **Veicoli di servizio da sbloccare** — auto della polizia (10 città senza errori), ambulanza (8 consegne), autopompa (3 sfide del giorno e 4 bonus di campo prove o parcheggio), elicottero (gli altri tre più 7 sfide). Possono violare le regole, il traffico si sposta, e l'elicottero sorvola il traffico e atterra a bassa velocità.
- **Eventi ed extra** — campionati di 7, 10 o 15 tappe e tour di otto tappe di un paese (`--champ`, `--tour`, codice `TCC1-…`); sfida settimanale con un modificatore a rotazione (`--weekly`); import ed export dei fantasmi (`--ghost`, `--ghost-export`); gruppo visibile di 8–16 rivali con griglia, griglia invertita e giro di qualifica (`--pack`, `--inverted`, `--qualify`); schermo diviso per 3–4 giocatori con completamento CPU (`--players`); bivi (veloce a sinistra, panoramico a destra) con l'elicottero che indica la strada; inseguimento con l'auto della polizia; catena di sorpassi da 200 a 2000; garage dove le monete comprano potenziamenti (`--garage`, `--buy`); stili musicali, mph, schemi di tasti e codici segreti di vernice (`--music`, `--mph`, `--keys`, `--secret`); sirene per l'auto della polizia, l'ambulanza e l'autopompa. Tutto si imposta dalla pagina **EXTRAS** della schermata iniziale (Backspace sulla schermata del veicolo). Un campo codice (⌨ nel browser) accetta un campionato, una tappa, un fantasma, una parola di vernice, DAILY o WEEKLY.
- **Veicoli speciali nel traffico** — Ventinove veicoli speciali condividono strada e cielo: nove volano (aereo di linea, biplano, mongolfiera, dirigibile, drone, caccia, parapendio, eliambulanza, UFO), più l'auto della polizia che ti insegue e l'elicottero del traffico sopra città e code. Sirene, luci e suoni sono diversi per ciascuno; i velivoli non ti urtano mai.
- **Dodici tappe scelte** — Tappe con tracciato fisso, meteo e ora del giorno: elencale con --showcase, avviane una con --showcase N oppure apri la versione web con ?showcase=N.
- **Corse registrate e il Regista** — `--record FILE` (con `--code`, `--showcase` o `--word`) esegue la tappa a passo fisso di 1/60 s e scrive i tasti tenuti premuti; `--verify FILE` li riproduce senza finestra e stampa tempo e punteggio reali; `--film FILE --out DIR --size 1920x1080 --fps 30` renderizza la corsa in nativo a qualsiasi dimensione, con cineprese in movimento, in fotogrammi PNG.
- **La strada di un testo** — `--word "TESTO"` / `?word=TESTO`: una parola, un nome o un verso diventa una tappa. Ogni quarto delle lettere sceglie un paesaggio, la quota di vocali regola le colline, le alternanze vocale–consonante regolano le curve, il numero di lettere regola la lunghezza.
- **L'Eco** — `--echo` / `?echo` in Endless: le auto che hai guidato negli ultimi tre giri tornano come traffico solido, a due secondi l'una dall'altra; per battere un giro passato devi raggiungerlo e superarlo.
- **La città si ricorda di te** — ogni città di una tappa conserva una reputazione tra una corsa e l'altra (da -3 a 3). Attraversala senza infrazioni e sale; da 2 i semafori passano all'onda verde. Commetti infrazioni e scende; da -2 la polizia tollera molta meno velocità.
- **Classifica verificata** — aggiungi un file di corsa in `leaderboard/runs` con una pull request; la CI riesegue ogni corsa con il gioco stesso (`turbo --board DIR`) e pubblica `LEADERBOARD.md`. Compaiono solo i tempi rigiocati e una corsa che non arriva al traguardo è respinta.
- **Staffetta per lettera** — `turbo --letter run.tcr --name TU` trasforma una corsa in una sfida di testo; un amico la apre con `--letter FILE`, guida la stessa tappa e risponde con `--answer CORSA`, e il gioco dice chi ha vinto e di quanto.
- **Copilota vocale** — `?voice`: note da rally (« destra 3 lungo, si stringe ») pronunciate dal browser nella lingua dell'interfaccia, una volta per curva, circa due secondi e mezzo prima.
- **Corsa a orecchio** — `?ear`: lo schermo si spegne; un suono stereo sta dal lato in cui si trova il centro della strada, sale con la velocità e vibra vicino al bordo, mentre il copilota annuncia le curve.
- **Scuola guida** — `--school` elenca quattro lezioni (restare sulla strada, mani gentili, guida pulita, tempo di scorta); `--school N CORSA` valuta una corsa registrata da come hai guidato, non solo dall'arrivo.
- **La Discesa** — `--descent [SEME]` / `?descent=SEME`: una strada in cui ogni pezzo è una copia più piccola del precedente con una curva più stretta, come uno zoom in una spirale. Ha un normale codice di tappa, quindi si può condividere, registrare e verificare.
- **Partitura** — `--melody "C4 E4 G4"` / `?melody=…`: una melodia scritta con i nomi delle note diventa una tappa (salite e discese disegnano la strada, l'estensione le colline); `--midi FILE` fa il contrario e scrive la strada di qualsiasi tappa come melodia MIDI.
- **Atlante vivo** — `--atlas X,Y` / `?atlas=X,Y`: un mondo senza fine in cui le due coordinate sono tutto l'indirizzo. Ogni giocatore vede la stessa terra senza server, le tessere vicine condividono il paesaggio e intorno alla tessera viene stampata una piccola mappa.

## Come si colloca, con onestà

Abbiamo confrontato TURBOCURSA, a novembre 2026, con i giochi di corse pseudo-3D open source e commerciali che abbiamo trovato. I fatti vengono da pagine pubbliche; i giudizi sono nostri e, poiché abbiamo scritto noi il codice, leggili con questa riserva.

- Dove vince: licenza Apache-2.0 e nessuna risorsa di altri giochi (Cannonball richiede le ROM originali e il suo core libretro è non commerciale; javascript-racer è un piccolo tutorial), lo stesso codice per desktop e browser, 8 lingue, un binario di circa 2,5 MB e circa 200 test automatici.
- Nelle modalità è alla pari con i giochi retro commerciali: carriera, campionati, tour per paese, sfide giornaliere e settimanali, rally, schermo diviso per 3–4, fantasmi, un editor di tappe e dodici tappe scelte.
- Dove perde: immagine e grafica. L'immagine di base è 640×400 ingrandita e i veicoli sono forme semplici, lontani dalla rifinitura di Slipstream o dall'aspetto 4K di Horizon Chase.
- Dove perde: le prove. Un solo autore e una prima versione a novembre 2026, senza tester esterni, mentre i giochi commerciali hanno migliaia di recensioni di giocatori e anni di messa a punto.
- Dove perde: tappe e musica. La maggior parte delle tappe è generata da un seed, mentre i titoli commerciali offrono decine di piste disegnate a mano e colonne sonore composte; la nostra è sintetizzata e non è mai stata ascoltata su casse vere.
- Nessun legame con giochi o marchi commerciali; non sono stati copiati codice, risorse o marchi.

L'audit della versione 1.20.0 ha eseguito test con input ostili su ogni tappa e classe di veicolo e ha trovato due difetti veri: una vista più piccola di 16×10 pixel mandava in crash il rendering e una posizione NaN della sirena poteva rovinare il mix stereo. Entrambi sono corretti e coperti da test.

Contribuire: vedi CONTRIBUTING.md (regole clean-room; benvenuti i rapporti di playtest e di prova su Linux vecchi). Licenze delle dipendenze: THIRD_PARTY_LICENSES.md.

## Limiti

- La versione WebAssembly e l'uscita audio nativa (`--features audio`, cpal) non hanno potuto essere compilate né provate nell'ambiente di sviluppo; la logica che incapsulano è coperta da test. Il suono sintetizzato è stato verificato numericamente, non all'orecchio.
- I tracciati sono generati: la difficoltà varia col seed (un bot al 70% di acceleratore completa 60 tappe su 60, al 55% anch'esso 60 su 60, ma con soli 0,6 s di margine).
- Non è la copia di alcun gioco commerciale e non è affiliato ad alcuno.
- Velocità: sulla macchina di sviluppo una build nativa release impiega circa 13 ms per frame (99° percentile: 23 ms), quindi macchine più lente possono scendere sotto i 60 fps; la versione browser non è stata misurata.
- Paesi: ne sono inclusi 196 (i 193 membri ONU più Vaticano, Palestina e Taiwan); i colori delle bandiere sulle auto sono approssimativi e i nomi dei paesi nei menu sono solo in inglese (il selettore web usa i nomi tradotti dal browser).
- Carriera: i rivali sono simulati a partire dal tempo di riferimento del pilota automatico. La curva di difficoltà è stata verificata con piloti sintetici (il ritmo di riferimento vince la coppa nazionale in Bronzo e perde la Coppa del Mondo in Diamante), non con giocatori reali, e la pagina web è stata provata solo con un motore simulato.
- Livelli di difficoltà, le 19 classi di veicoli, ostacoli e bonus sono stati bilanciati solo con piloti simulati e test automatici, non con giocatori reali; i compromessi sono plausibili, non calibrati. Gli sprite sono semplici disegni a pixel e il banner del checkpoint mostra ancora «+30» a ogni livello.
- La versione web è stata eseguita con il vero motore WebAssembly solo in Chromium headless (non su telefoni reali), l'audio nativo non è mai stato ascoltato su un dispositivo reale e il gamepad nativo (Linux, `/dev/input/js0`) è stato provato solo tramite il suo decodificatore, non con un gamepad fisico; sugli altri sistemi la versione nativa non ha ancora il gamepad.
- Il bilanciamento di carburante, polizia, animali, danni e rivali del rally è stato verificato solo con piloti simulati, non con giocatori reali.
- Le regole di città, coda, deviazione e veicoli di soccorso sono state bilanciate e provate solo con piloti simulati, non con giocatori reali.
- L'equilibrio di missioni, campo prove e parcheggi e le soglie di sblocco sono stati tarati solo con piloti simulati, non con giocatori reali.
- I nuovi eventi ed extra sono stati provati solo con piloti simulati e controlli automatici: l'audio (stili musicali, sirene) non è stato ascoltato, nulla è stato provato su un gamepad fisico o su un telefono, il bilanciamento non è stato giocato da persone reali e le classifiche online mancano perché richiedono un server.
- Le dodici tappe scelte sono diverse di proposito, ma nessuno oltre all'autore le ha giocate. Il confronto con altri giochi si basa su pagine web pubbliche lette a novembre 2026 e sui nostri test: non abbiamo giocato i titoli commerciali.

## Licenza

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).
