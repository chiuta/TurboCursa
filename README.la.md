[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

# **TURBOCURSA**

Versio: 1.20.1 · Ultimo renovatum: 2026-11-22

## Quid sit

TURBOCURSA est ludus certaminis autocinetici arcadici pseudo-tridimensionalis, in Rust scriptus ratione "clean-room": machina, ars, musica et nomen propria, sine ullo codice, instrumento vel signo mercatorio alicuius ludi exstantis. Omnia, quae vides et audis, ex semine generantur: arbores fractales, saxa, nubes, nebulae, aurora et vexilla Mandelbrotiana ad loca temporis notandi, item musica et sonus machinae procedurales. Bibliotheca nuclearis nullas dependentias tempore currendi habet.

Undeviginti regiones generatae: silva, desertum, crepusculum, arbores mundi colossae, quarum comae in nubibus abscondunt, mensae montanae rubrae stratificatae, insulae volitantes cum cataractis et planeta anulato, lacus speculum sub duabus lunis, tundra aurorae cum nive cadente, mons ignivomus cum venis lavae, columna fumi fractalis et fulmen recursivum, abyssus sole illustrata cum corallio et fuco, cosmos cum nebula ex copia Juliae et via iridis, arx neonica ex pyramidibus Sierpinskianis et massis Mengerianis, et silva mycelii fulgens. Quaevis stadii pars unam regionem classicam et tres recentiores ordine ex semine determinato concatenat. Adhuc sex mundi, possibiles et impossibiles: mundus inversus cum altera serie montium e caelo pendente, desertum prismaticum sub fasciis aurorae spectralibus, mundus horologicus ingentium rotarum dentatarum volventium, mare nubium, foramen nigrum cum anulo accretionis lente deflexo, et fauces fractales ex stratis fasciatis.

## Usus

- Nativum: `cargo run --release --features native --bin turbo` (adde `--versus` pro 2 lusoribus, `--daily` pro stadio cotidiano, `--seed N` pro stadio fixo, `--lang xx` pro lingua).
- Rete: `./build_web.sh` unum fasciculum sine nexu efficit `dist/turbocursa.html` (moderamina tactilia, selector linguae, optimum personale). Parametri: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Moderamina: sagittae vel WASD, Spatium = turbo, Enter = iterum conari, M = silentium. Lusor 2: WASD + Shift sinister.
- Interfacies et documenta: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. Textus in ludo typo pixelorum utitur; accentus ut nota supra litteram pinguntur.
- Modi: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (certare cum aemulo computatrali), `--versus` (2 lusores); rete: `?mode=NAME`. Cursus honorum: `--career` (divisiones, ligae et pocula, servatum)
- Demonstratio: `--demo` sinit pilotum artificialem in omni modo omni difficultate, stadium post stadium, agere (autocinetum demonstrationis defensum est et nullo carburante utitur; nihil servatur)
- Mora: `Esc` stadium currens sistit (Esc continuat, Enter restituit); ludus etiam sistit cum fenestra focum amittit. `--calm` (vel optio systematis de motu minuendo in navigatro) quassationem scaenae tollit et fulgura mitigat; `--help` et `--version` optiones enumerant.

## Modi ludendi

- **Expeditio** — Horologium vince per quattuor regiones generatas; loca temporis notandi tempus addunt.
- **Certamen temporis** — Nullum commercium, horologium sursum numerat: quam celerrime perfice.
- **Infinitus** — Circuitus sine fine: omnis circuitus est stadium novum generatum, +25 s unusquisque.
- **Hora pressa** — Commercium triplex; omnis praeteritio tibi 0,8 secunda emit.
- **Venatio globorum** — Sequere vestigia fractalia fluentia globorum; unusquisque tempus et combinationem addit.
- **Slalom anulorum** — Per anulos transi: omnis transitus multiplicatorem combinationis auget, error unum secundum constat.
- **Inversio** — Gubernatio in imaginem speculi vertitur sex secunda ex quaque quattuordecim.
- **Obscuritas** — Tenebrae: solus conus luminum anteriorum visibilis est, regio est rumor.
- **Zen** — Nullum horologium, nullum commercium, nulli casus: modo per regiones infinitas vehere.
- **Contra CPU** — Cum aemulo computatro in eodem stadio certa, scaena divisa.
- **2 lusores** — Duo homines, unum stadium, scaena divisa: qui primus ad metam pervenit vincit.

## Cursus honorum

Cum `--career` incipe (rete: `?mode=career`). Progressus automatice servatur (fasciculus `~/.turbocursa_career` nativum, `localStorage` in navigatro).
- **Divisiones** — Aes, Argentum, Aurum, Platinum, Adamas. Quaeque tempestas est liga sex dierum certaminum cum 12 agitatoribus: primi tres ascendunt, ultimi tres descendunt; victor Adamantis locum extraordinarium ad Poculum Mundi lucratur.
- **Pocula cum rotis eliminationis** — Tempus tuum circuitus cum aemulis simulatis comparatur, quorum vis cum poculo et divisione crescit; tardissimi in qualibet rota eliminantur (16 → 8 → 4 → ultimum certamen in poculo nationali; usque ad 32 → 24 → 16 → 8 → 4 → ultimum certamen in Poculo Mundi).
- **Qualificationes multiplices** — Duae occasiones *repechage* in quoque poculo: si eliminatus es, optimi eliminatorum iterum certant et primi duo redeunt.
- **Scala** — Ad ultimum certamen **poculi nationalis** perveni ut ad **poculum continentale** te qualifices; ad eius ultimum certamen perveni pro **poculo intercontinentali**; ad id ultimum certamen perveni pro **Poculo Mundi**.
- **Omnis terra** — 196 terrae in sex continentibus; etiam poculum nationale cuiusvis alterius terrae ingredi potes (pocula hospitum) et pro unoquoque tropaeum in armario tropaeorum colligere.
- **Ordines** — ordo mundanus 300 agitatorum et te, ordo nationum, tabula ligae et statistica tua.

## Autocineta terrarum

Omnis terra suum autocinetum certaminis habet: vestem ex coloribus nationalibus pictam (approximatam, artem originalem) cum tabula numerali, et formam gubernationis (velocitas summa, acceleratio, tenacitas, 2-4 onera turbo). Forma est ratio summae nullae, itaque nulla terra autocinetum stricte melius habet. Elige per `--car RO` (vel `--car random`), `?car=RO` in rete, vel omnia in Garagio cursus honorum inspice; in cursu honorum autocinetum tuae terrae automatice adhibetur.

## Difficultas, vehicula, impedimenta et bona

- **5 gradus difficultatis** — Facilis, Normalis, Difficilis, Peritus, Insanus: horologium initiale et bona locorum temporis (×2,0 … ×1,6), copiam et celeritatem commercii, quot impedimenta et bona in via iaceant, et quantum celeritatis casus constet, scalant. In modo cursus honorum gradus etiam aemulos simulatos fortiores vel infirmiores facit.
- **19 classes vehiculorum** pro autocineto tuo: autocinetum sportivum, sedan, microautocinetum urbanum, plaustrum onerarium, plaustrum articulatum (TIR), cyclomotor, motocyclus, motocyclus triplex, tuk-tuk, quadricyclus, buggy, autocinetum formulae, autocinetum rallye, pickup, furgonetta, autobus, tractor, autocinetum splendidum (limusina) et plaustrum monstrum. Quaeque vestem et formam gubernationis terrae servat et suum compromissum addit: velocitatem summam, accelerationem, tenacitatem, latitudinem, resistentiam casuum et horologium. Vehicula duarum rotarum angusta, agilia et fragilia sunt; autobuses, tractores et plaustra monstra lata et dura sunt; autocinetum formulae est celerrimum et fragilissimum.
- **Commercium mixtum**: autocineta, microautocineta, plaustra, plaustra articulata, autobuses, tractores, motocycli et motocycli tripli; quo altior gradus, eo plura vehicula gravia.
- **In via**: impedimenta (coni, maculae olei, claustra, foveae, lacunae, lutum) et bona (+4 s, onus turbo additum, impetus celeritatis, scutum, nummi, commercium congelatum, ×2 puncta). Effectus activi ut vittae coloratae sub horologio apparent.
- **Tabula selectionis** in initio cuiusque ludi: ← → vehiculum, ↑ ↓ difficultas, Enter ad incipiendum, Backspace ad redeundum. `--class` / `--level` / `--nopick` (nativum) vel `?class=…&level=…` / duo selectores (rete) eam omittunt; in modo cursus honorum lineis *Difficultas* / *Vehiculum* centri utere.

## Mundus, systemata et instrumenta

- **Tempestas et superficies** — 11 tempestates (serenum, pluvia, tempestas, nebula, nix, nivis turbo, tempestas arenae, grando, glacies nigra, aestus, cinerum casus) et 6 superficies (asphaltum, lacus congelatus, planities salis, ager lavae, dunae, palus) tenacitatem, visibilitatem et speciem mutant; relinque eas in Auto vel elige (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Dies et nox** — aurora, dies, crepusculum vel nox (`--time`, `?time=`), cum luminibus anterioribus, stellis et grillis.
- **Vita iuxta viam** — pontes, tunnelli, viaductus et angustiae montanae; transitus ferroviarii cum trenis; animalia vagantia; clivi et tabulae accelerationis; vigiles qui velocitatem excedentes persequuntur (capi disqualificationem significat).
- **Carburans et damnum** — carburans consumitur et stationes id replent; casus corpus et machinam laedunt (minor velocitas summa, tardior acceleratio, laxior gubernatio) et stationes ea reficiunt.
- **Cista velocitatum, pneumatica et temperatio** — cista velocitatum automatica vel manualis (E / Q mutant, T commutat); pneumatica viae, pluviae, nivis et extra viam et quattuor temperationes (aequilibrata, sprint, pressio deorsum, oeconomia): `--tyre`, `--setup`.
- **Gradus 0–999 et ludus responsabilis** — gradus tuus cum experientia crescit et difficultatem scalat (`--rank N` ad superandum); series dierum numeratur, admonitio post longam sessionem intermissionem suadet et nuntius dicit quando hodie satis sit.
- **Insignia et collectiones** — 25 insignia et collectio classium, tempestatum, superficierum, horarum diei et terrarum peragratarum.
- **Provocatio cotidiana** — `--daily` / `?daily`: idem stadium, vehiculum et condiciones omnibus, cum brevi codice eventus ad comparandum.
- **Umbra** — optimus cursus tuus in stadio ut umbra cyanea cum differentia temporis iterum agitur (servatum in `~/.turbocursa_ghost_*` vel `localStorage`; optimum in semine fixo vel stadio cotidiano).
- **Rallye** — `--rally` / `?mode=rally`: quinque stadia ab aurora ad noctem cum tempestate et superficie mutantibus; damnum, carburans et usus pneumaticorum transferuntur; minuta in parco servitii contra te numerantur; locus finalis contra 15 turmas simulatas computatur.
- **Modus photographicus** — P camera libera (sagittae movent), H HUD ostendit vel celat, C PNG servat (`turbocursa_photo_N.png`; in navigatro deponitur).
- **Moderamina** — tabula clavium, bullae tactiles, moderator ludi in navigatro (bacilli vel d-pad gubernant, RT/A acceleratio, LT/B frenum, X turbo, Start intrare, Select retro, LB/RB velocitates, Y manualis) et gubernatio inclinatione in telephonis (bulla ⟲).
- **Accessibilitas** — filtra pro caecitate colorum (`--colorblind protan|deutan|tritan|contrast`), adiumenta quae flexus tenent, autocinetum recentrant et muros mollient (`--assist 1..3`), modus lentus (`--slow 70` = 70% velocitatis summae) et interfacies magna (`--large`).
- **Sonus** — machina procedularis cum velocitatibus, ventus, pluvia, tempestas, grando, sirenae, cornua trenorum, glacies, sonus monitorius carburantis, machina laesa et voces animalium.
- **Designator stadiorum et codices** — `--design` (rete: `?mode=design`): elige semen, modum, vehiculum, gradum, tempestatem, superficiem, tempus, quattuor regiones, quam sinuosa et collinosa sit via et quam longa; tabula viam praevidet. Quodque stadium brevem codicem erroribus typographicis probatum `TCS1-…` habet: age eum per `--code CODE` vel `?code=CODE`; duodecim stadia selecta cum dispositionibus fixis: `--showcase` ea enumerat, `--showcase N` unum agit; in versione retiali preme L ut ostendatur et nexus copietur.
- **Urbes et leges viae** — quodque stadium urbes cum viis latis et vicis transit: frontes, pedamenta, transitus pedestres, lumina viaria (viride, flavum, rubrum), pedites et limes velocitatis. Lumen rubrum transire, velocitatem excedere vel peditibus viam non cedere vigiles advocat (in Facili multa tempus constat pro eo); peditem percutere tempus et damnum constat.
- **Agitatio responsabilis remuneratur** — ad lumen rubrum stare, viam cedere, limitem servare et urbem sine delicto transire puncta, tempus et multiplicatorem usque ad x3 lucratur ("GOOD DRIVER", "CLEAN CITY"); omne delictum seriem restituit. Ambulantiam vel currum vigilum ignis cum sirena activa praeterire sinere etiam remuneratur, eam impedire est delictum.
- **Congestiones, deverticula et RadarMap** — quaedam stadia congestionem commercii habent: agmen stans cum hiatu sinuoso per quem repere potes (in eum incurrere est casus). Via accessoria dextra ante congestionem ad viam liberam ducit; RadarMap in HUD cum directione sursum viam anteriorem, urbes, congestionem rubram, deverticulum viride, lumina viaria et tempus ad congestionem in via principali versus exitum transeundam ostendit.
- **Vehicula emergentiae et helicoptera** — ambulantiae et currus vigilum ignis cum luminibus micantibus praetereunt; locus accidentis (helicopterum quod in via aterrat dum appropinquas, ambulantia et currus vigilum ignis) lineam dextram claudit et sinistram apertam relinquit; helicopterum commercii super urbes et congestiones haeret.
- **Vehicula specialia in via et in caelo** — 29 genera commercium communicant: ambulantia, currus vigilum ignis, vomer nivis, plaustrum tractorium, opera viaria, scopator, vehiculum pecuniae, autobus scholaris, taxi, plaustrum militare, furgonetta glaciei lactae, tractor, plaustrum purgamentorum, autobus urbanus, cisterna carburantis, mixtor caementi, furgonetta postalis, limusina, autocinetum habitabile et motocyclus tabellarius, praeterea novem aëronaves (aëronavis vectoria, biplanum cum vexillo, aërostatum aere calido, navis aëria, drone tabellarius, aëroplana pugnatoria, parapendium, ambulantia aëria, UFO) quae umbram in via iaciunt et numquam tecum collidunt. Quodque suum aspectum et sonum habet.
- **Missiones, campus probationis, stationes** — fasciculum vel vectorem excipe et ad portum trade antequam horologium exhauriatur; via campum probationis (clivum, anulos slalomi, clivum) et areas stationandi per pontes signis instructos nuntiatas habet, quaeque bonum solvit.
- **Vehicula servitii aperienda** — currus vigilum (10 urbes purae), ambulantia (8 traditiones), currus vigilum ignis (3 provocationes cotidianae et 4 bona campi probationis vel stationis), helicopterum (tria alia plus 7 provocationes cotidianae). Leges viae frangere possunt, commercium cedit, et helicopterum super commercium volat et lente aterrat.
- **Eventus et additamenta** — campionatus 7, 10 vel 15 stadiorum et circuitus octo stadiorum terrae (`--champ`, `--tour`, codex `TCC1-…`); provocatio hebdomadalis cum modificatore rotante (`--weekly`); importatio et exportatio umbrarum (`--ghost`, `--ghost-export`); agmen visibile 8–16 aemulorum cum cratibus, crate inversa et circuitu qualificationis (`--pack`, `--inverted`, `--qualify`); scaena divisa 3–4 lusorum cum CPU supplente (`--players`); bivia viae (celeris sinistra, amoena dextra) cum helicoptero viam monstrante; persecutio cum curru vigilum; catena praeteritionum 200 usque ad 2000 valens; garagium ubi nummi emendationes emunt (`--garage`, `--buy`); genera musicae, mph, dispositiones clavium et codices picturae secreti (`--music`, `--mph`, `--keys`, `--secret`); sirenae pro curru vigilum, ambulantia et curru vigilum ignis. Haec omnia in pagina **EXTRAS** tabulae initialis (Backspace in tabula vehiculi) constitui possunt. Ibi campus codicis (⌨ in navigatro) campionatum, stadium, umbram, verbum picturae, DAILY vel WEEKLY accipit.
- **Duodecim stadia ostensionis** — Stadia selecta cum dispositione, tempestate et hora diei fixis: enumera cum --showcase, unum age cum --showcase N, vel versionem retialem aperi cum ?showcase=N.

## Quomodo comparetur, sincere

TURBOCURSA mense Novembri 2026 cum ludis certaminis pseudo-tridimensionalibus aperti fontis et commercialibus, quos invenire potuimus, comparavimus. Facta ex paginis publicis veniunt; iudicia nostra sunt, et quia codicem scripsimus, ea hoc animo lege.

- Ubi vincit: licentia MIT et nulla instrumenta ex alio ludo (Cannonball ROM originales requirit et nucleus eius libretro non commercialis est; javascript-racer est parvum tutorium), una basis codicis pro mensa et navigatro, 8 linguae, binarium circiter 2,5 MB et circiter 200 probationes automaticae.
- In modis par est ludis retro commercialibus: cursus honorum, campionatus, circuitus terrarum, provocationes cotidianae et hebdomadales, rallye, scaena divisa 3–4 lusorum, umbrae, designator stadiorum et duodecim stadia selecta.
- Ubi vincitur: imago et ars. Imago fundamentalis 640×400 amplificata est et vehicula sunt formae simplices, longe a nitore Slipstream vel specie 4K Horizon Chase.
- Ubi vincitur: probatio. Unus auctor et prima editio mense Novembri 2026, sine probatoribus externis, cum ludi commerciales milia recensionum lusorum et annos temperationis habeant.
- Ubi vincitur: stadia et musica. Plurima stadia ex semine generantur, cum tituli commerciales decades viarum manu designatarum et soni compositi praebeant; noster synthesi factus est et numquam per veros sonorum emissores auditus.
- Nulla affinitas cum ullo ludo vel signo commerciali, et nullus codex, instrumentum vel signum mercatorium exscriptum est.

Recensio pro versione 1.20.0 probationes inputorum hostilium per omne stadium et classem vehiculi egit et duos errores veros invenit: visus minor quam 16×10 pixela redditorem confregit, et positio sirenae NaN mixtionem stereo corrumpere potuit. Ambo correcti et probationibus tecti sunt.

Contributio: vide CONTRIBUTING.md (regulae "clean-room"; relationes probationis ludendi et Linux veterum gratae sunt). Licentiae dependentiarum: THIRD_PARTY_LICENSES.md.

## Limites

- Versio WebAssembly et exitus soni nativus (`--features audio`, cpal) in ambitu scribendi construi vel probari non potuerunt; logica quam involvunt probationibus tegitur. Sonus synthetizatus numeris, non aure, probatus est.
- Viae generantur: difficultas pro semine variat (robot cum 70% acceleratoris 60 ex 60 stadiis perficit, cum 55% etiam 60 ex 60, sed cum solo 0,6 s reliquo).
- Non est exemplum ullius ludi commercialis nec cum ullo affinis.
- Celeritas: in machina scribendi constructio nativa emissionis circiter 13 ms per tabulam capit (centesimum nonagesimum nonum percentile 23 ms), itaque machinae tardiores infra 60 fps descendere possunt; versio retialis non mensurata est.
- Terrae: 196 includuntur (193 membra ONU plus Civitas Vaticana, Palaestina et Taiwan); colores vexillorum in autocinetis approximati sunt et nomina terrarum in indicibus solum Anglice sunt (selector autocineti retialis nominibus ab ipso navigatro translatis utitur).
- Cursus honorum: aemuli ex tempore referentiae autopilotae simulantur. Curva difficultatis cum agitatoribus syntheticis probata est (ritmus par poculum nationale aeneum vincit, Poculum Mundi adamanteum amittit), non cum lusoribus veris, et pagina cursus honorum retialis solum contra machinam substitutam probata est.
- Gradus difficultatis, 19 classes vehiculorum, impedimenta et bona solum cum agitatoribus simulatis et probationibus automaticis aequilibrata sunt, non cum lusoribus veris; compromissa credibilia sunt, non temperata. Sprites vehiculorum sunt simplicia pixelorum picta, et vexillum loci temporis notandi adhuc "+30" in omni gradu legit.
- Versio retialis cum vera machina WebAssembly solum in Chromium sine capite hic currebat (non in telephonis veris), exitus soni nativus numquam in vero dispositivo auditus est, et suffragium moderatoris ludi nativum (Linux `/dev/input/js0`) solum per decodificatorem probatum est, non cum moderatore physico; alia systemata moderatorem nativum nondum habent.
- Aequilibrium carburantis, vigilum, animalium, damni et aemulorum rallye solum cum agitatoribus simulatis probatum est, non cum lusoribus veris.
- Leges urbium, congestionum, deverticulorum et vehiculorum emergentiae solum cum agitatoribus simulatis aequilibratae et probatae sunt, non cum lusoribus veris.
- Aequilibrium missionum, campi probationis et stationum et limina apertionis solum cum agitatoribus simulatis temperata sunt, non cum lusoribus veris.
- Novi eventus et additamenta solum cum agitatoribus simulatis et probationibus automaticis probata sunt: sonus (genera musicae, sirenae) non auditus est, nihil in moderatore physico vel telephono temptatum est, aequilibrium ab hominibus veris non lusum est, et tabulae principum in linea non includuntur quia servitore egent.
- Duodecim stadia ostensionis de industria differunt, sed nemo praeter auctorem ea lusit. Comparatio cum aliis ludis in paginis retialibus publicis mense Novembri 2026 lectis et in probationibus nostris nititur: titulos commerciales non lusimus.

## Licentia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Graphica
Redditor programmatus 640x400 (sine GPU, sine dependentiis): via per segmenta proiecta, caelum parallacticum cum sole/luna,
stellae, nubes et iuga; caligo atmosphaerica; illuminatio fulgoris additiva (lampades, lumina posteriora LED, flammae turbo);
particulae (pulvis, scintillae, flammae); ordo post-processus in `src/fx.rs`: obscuratio radialis celeritatis, bloom, aberratio
chromatica, vignettatio, tonemapping ACES, gradatio per biomam, granum pelliculae.
`cargo run --release --example bench` pretium tabulae imprimit.

## Generatio fractalis (`src/fractal.rs`)
Haec omnia ex semine stadii in initio derivantur (sine instrumentis):
- sonus valoris periodicus, fBm et multifractalia iugata;
- arbores ramosae recursivae (latifoliae, frondes coniferae cum ramulis sibi similibus, arbores nudae), ante-redditae
  in sprites mip-mappatos; saxa illuminata fBm perturbata;
- vittae Mandelbrotianae (coloratio levis) ut vexilla locorum temporis notandi;
- nebula fBm domino distorta, nubes fBm, cortinae aurorae fBm, series montium iugatae cum apicibus nivalibus;
- via ipsa: flexus, clivi et tonus soli sunt specimina fBm, itaque quaeque iteratio nova via est.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` primum vexillum loci temporis notandi reddit.

## Modi, sonus, semina
- **Versus (2 lusores, scaena divisa):** `cargo run --release --features native --bin turbo -- --versus`
  P1 sagittae + Spatium (turbo), P2 WASD + Shift sinister. Idem stadium ambobus; qui primus ad metam pervenit vincit. Rete: `?versus`.
- **Stadium cotidianum:** `-- --daily` (vel rete `?daily`): idem semen omnibus per diem UTC. `--seed N` / `?seed=N` pro fixo.
- **Sonus:** plene procedularis (`src/audio.rs`): exemplar machinae cum velocitatibus, ventus, strepitus extra viam, sibilus turbo, effectus casus /
  loci temporis notandi / metae, musica generativa (scala per biomam, tempo celeritatem sequitur). In navigatro incipit
  prima clavis pressa vel tactu (M = silentium). Reproductio nativa: `--features audio` (cpal; fasciculos evolutionis ALSA in Linux requirit).
  `cargo run --release --bin dump -- frames 1` etiam `frames/audio.wav` ex cursu roboti scribit.
- Instrumenta (arbores fractales, texturae caeli, vexilla Mandelbrotiana) semel, parallele, generantur et pro iterationibus in cella servantur.
