[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Versia: 1.20.1 · Ultimo nevipe: 2026-11-22

## So si

TURBOCURSA si jekh pseudo-3D arcade cursa, ramome ando Rust pe clean-room sistema: aver motoro, aver pikturi, aver muzika ta aver nav, bi kodo, bi resursi vaj marke ki ni jekh avri ghera save si. Sa so dikhes ta ašunes kerelpe andar jekh seme (seed): fraktalikane kaštura, bara, kalo, nebulozi, aurora ta bannera le Mandelbrot-oskere ando kontrolna thana, ta jekh procedurali muzika ta o zumi le motoreskero. E bari biblioteka naj pe-late zavisimosti ando vaxt le jilimasko.

Deșuenja pandž kerde peizaži: veš, pustia, sumeraki, bare lumaskere kaštura save lengere kaštura garuven ande o kalo, lole stratifikime mesi, plutitorna ostrovi le kataraktenca ta jekh planeta le gerdanenca, jekh ogleda-ezero tele duj čhonuta, jekh tundra le aurora ta le ningimaske ivenca, jekh vulkano le lavakere žilenca, jekh fraktalikano stlpo thuvako ta rekursivo brišind-bijav, jekh khamesko bezdno le koralenca ta le kelpenca, jekh kosmoso le Julia nebulozonca ta jekh ceveno drom, jekh neono citadela andar Sierpinski piramidi ta Menger blokuri, ta jekh svetljo džungli andar micelio. Sako etapo phandel jekh klasiko ta trin neve peizaži ando jekh seme-oskero rendo. Vaj šov nevi lumi, šaj ta našti: jekh obrnuto lumi le dujto planinake rodo so ašel tele andar o nebo, jekh prisma pustia tele spektrali aurora bande, jekh orologisko lumi bare ćerdine rotenca, jekh more le kalendar, jekh kalo dikhlipe le akretiono gerdanenca, ta jekh fraktalikano kanjon le bandime stratenca.

## Phiravipe

- Nativo: `cargo run --release --features native --bin turbo` (thov `--versus` vaš 2 khelutne, `--daily` vaš o dilesko etapo, `--seed N` vaš jekh fiksno etapo, `--lang xx` vaš e čhib).
- Web: `./build_web.sh` kerel jekh offline file `dist/turbocursa.html` (touch komandi, alosaripe le čhibako, personali ramomi rekordo). Parametri: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Komandi: strelki vaj WASD, Space = turbo, Enter = pale, M = bi zuma. Khelutno 2: WASD + zuralo Shift.
- Interfejso ta dokumentacia: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. O teksto ando khelipe lel jekh piksel font; akcentura si pheneno sar jekh semno upral e lil.
- Modi: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (cursa jekhe kompjuteroske protivnikoseha), `--versus` (2 khelutne); web: `?mode=NAME`. Karijera: `--career` (divizii, ligi ta kupi, garuvde)
- Demo: `--demo` mukhel jekhe AI pilotoske te vođinel sako modo pe sako nivelo teško, etapo palo etapo (e demo mašina si pe-lako štit ta naj-lake gorivo; ni so na garuvel)
- Pauza: `Esc` ačhel jekh etapo so džal (Esc butyarel, Enter pale kerel); o khelipe ačhel but kana o prozoro našavel o fokuso. `--calm` (vaj e sistemako nastrojka vaš kamle lava ando brauzeri) lel avri e ekraneskero treperipe ta nasvalo e svetlosa; `--help` ta `--version` ramon e opcii.

## Modi le khelipaske

- **Kampania** — Sikav o orologio prekal štar kerde peizaži; kontrolna thana thon vaxt.
- **Vaxteskero** — Naj trafiko, o orologio phiravel anglal: ačhel sar maj zurales.
- **Bikhatinde** — Sakoneste kruzi: sako kruzo si jekh nevo kerdo etapo, +25 s vaš sako.
- **Ora e butya** — Trin drom trafiko; sako ovrinipe del tut 0,8 sekundi.
- **Rodipe le sferenge** — Džan palal e fraktalikane drom le sferengo; sako thol vaxt ta kombo.
- **Slalom le gerdanenca** — Nakh prekal e gerdani: sako nakhipe baršol o kombo multiplikatoro, jekh gres kerel jekh sekundi.
- **Reversia** — O vođipe pheravel pe lesko ogleda šov sekundi ande sako deštuštar.
- **Blackout** — Kalipe: dikhelpe samo o konuso le fareskero, o peizažo si jekh vorba.
- **Zen** — Naj orologio, naj trafiko, naj nesreći: samo phir prekal bikhatinde peizaži.
- **Protiv CPU** — Kerel cursa jekhe kompjuteroske protivnikoseha pe o isto etapo, ekrano ando duj.
- **2 khelutne** — Duj manuša, jekh etapo, ekrano ando duj: o angluno ando kraj ginavel.

## Karijera

Startuin lestar `--career` (web: `?mode=career`). O progreso garuvelpe korkoro (jekh file `~/.turbocursa_career` nativo, `localStorage` ando brauzeri).
- **Divizii** — Bronzo, Rupuno, Somnakuno, Platino, Diamanto. Sako sezono si jekh liga vaš šov kolo le 12 vođitorenge: o trin maj šukar džan opre, o trin maj bilačhe džan tele; o šampiono le Diamantoskero lel jekh wild card vaš e Lumaski Kupa.
- **Kupi le eliminacia rundenca** — Ti vaxt le kruzoskero si pe-lako-lipe le simulime protivnikonca save lengero zuralipe baršol e kupaha ta e diviziaha; o maj zorale ikljon sako runda (16 → 8 → 4 → finalo ande jekh nacionali kupa; džikaj 32 → 24 → 16 → 8 → 4 → finalo ande e Lumaski Kupa).
- **But kvalifikacii** — Duj šansi *repešaž* vaš sako kupa: te ikljen avri, o maj šukar le eliminime kerel pale cursa ta o angle duj boldon.
- **Sprosta** — Ahtinel o finalo ti **nacionali kupa** te kvalifikuines pe ti **kontinentali kupa**; ahtinel lako finalo vaš e **interkontinentali kupa**; ahtinel kova finalo vaš e **Lumaski Kupa**.
- **Sako them** — 196 themen pe šov kontinenti; šaj te dines ande sako avre themeskere nacionali kupa (gostinde kupi) ta te lel jekh trofeo vaš sako ando trofeo-kasto.
- **Rangi** — jekh lumaskero rangi le 300 vođitorenge ta tu, jekh rangi le nacienge, e tabla le ligako ta ti statistika.

## Themeskere mašini

Sako them si les peskri cursaski mašina: jekh lakirimos pherdi pe lesko nacionalo rango (aproksimativo, originali pikturi) jekhe numeroha ta jekh profilo le vođipaskero (maxima zurali, zuripe, kapčipe, 2-4 turbo pherdipe). O profilo si jekh budžeto zero-sum, ta kaske naj nijekh them jekh strikto maj šukar mašina. Alos la le `--car RO` (vaj `--car random`), `?car=RO` ando web, vaj dikh len sa ando Garaž le karijerako; ande karijera e mašina ti peskere themeskiri ovel xasnisardi korkoro.

## Teško, vozila, pedepsi ta bonusi

- **5 nivelurja teško** — Lokho, Normalo, Tesko, Ekspertoso, Dilino: von bare/cine o starto orologio ta e bonusi le kontrolna thanengere (×2,0 … ×1,6), o kolipe ta e zuripe le trafikoske, sode pedepsi ta bonusi si pe drom, ta sode zuripe kerel jekh nesreći. Ande karijera, o nivelo kerel ti e simulime protivniki maj zorale vaj maj slabe.
- **19 klasi vozilo** vaš ti mašina: sporto mašina, sedano, cino gradesko mikromašina, kamiono, polupriklučka (TIR), moped, motocikla, trikla, tuk-tuk, kvadro, bagi, formula mašina, ralisko mašina, pikap, furgono, autobuzo, traktoro, limuzina ta monstro kamiono. Sako rakhel e themeskiri lakirimos ta e profilo le vođipaskero ta thol peskero kompromiso: maxima zurali, zuripe, kapčipe, bariba, rezistenca ki nesreći ta orologio. E duj-rotenge si tane, zurale ta nežne; e autobuzi, traktori ta monstro kamiona si bare ta zorale; e formula mašina si e maj zurali ta e maj nežno.
- **Mešavina trafiko**: mašini, mikromašini, kamiona, polupriklučki, autobuzi, traktori, motocikli ta trikli; so maj baro o nivelo, maj but ťažke vozila.
- **Pe drom**: pedepsi (konusi, ulejuko pjatni, barijeri, bore, balti, čik) ta bonusi (+4 s, ekstra turbo pherdipe, zuripe, štit, parale, trafiko ledeno, ×2 punkti). E aktivne efekti dikhenpe sar rangime linii tele o orologio.
- **Ekrano le alosaripaskero** ando start sakone khelipasko: ← → vozilo, ↑ ↓ teško, Enter te starsol, Backspace te boldes pe leste. `--class` / `--level` / `--nopick` (nativo) vaj `?class=…&level=…` / e duj selektori (web) nakhaven les; ande karijera, ekrano `Teško` / `Vozilo` ando hub.

## Lumi, sistemi ta instrumenti

- **Vremja ta površini** — 11 vremja (kuč, brišind, rakhlo, thuv, ningimo, dugo ningimo, kamoko brišind, bara brišindos, ledeno drom, taxlipe, bori), ta 6 površini (asfalto, ledeno ezero, lonoro, lavakero kheto, dyuni, balta) paruven o kapčipe, e dikhlipe ta o dikhipe; mukh len pe Auto vaj alos len (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Džives ta rat** — vuštaripe, džives, sumeraki vaj rat (`--time`, `?time=`), le fareskenca, le čeralenca ta le cvrčoskenca.
- **Dživipe paše o drom** — mostura, tuneli, viaduktura ta planinake nakhipe; železnike nakhipe le vozonenca; phirutne džuvlja; rampi ta bustoske plošči; policia save ikalen e zurale vođitoren (te le ikalen si diskvalifikacia).
- **Gorivo ta nesreći** — o gorivo našavel pes ta e stancie pherdon les; e nesreći xasaren o korpo ta o motoro (cini maxima zurali, maj bilačhe zuripe, maj slabo vođipe) ta e stancie kerel len.
- **Vitesa, gume ta setup** — automatika vaj manuali vitesa (E / Q paruvel, T paruvel o modo); gume vaš drom, brišind, ningimo ta avri-drom ta štar setupura (balansirime, sprint, pritisk tele, ekonomia): `--tyre`, `--setup`.
- **Rango 0–999 ta odgovorno khelipe** — ti rango baršol e eksperienciaha ta kerel o teško (`--rank N` te paruves); gindolpe jekh dživesko red, jekh sikavipe sugerisardo te ačhes palo bari sesia ta jekh sikavipe phenel kana si dosta vaš avdive.
- **Znaki ta kolekcii** — 25 znaki ta jekh kolekcia le klasenge, vremjake, površinenge, vaxtenge le dilesko ta themenge pe save phirdan.
- **Dilesko pokušaj** — `--daily` / `?daily`: o isto etapo, vozilo ta kondicii vaš sako manuš, jekhe cine kodoha le rezultatoske vaš te sikaven.
- **Duxo** — ti maj šukar cursa pe jekh etapo pale khelelpe sar jekh kaljo duxo jekhe vaxteskere diferencaha (garuvdo ando `~/.turbocursa_ghost_*` vaj `localStorage`; maj šukar pe jekh fiksno seme vaj o dilesko etapo).
- **Rali** — `--rally` / `?mode=rally`: pandž etapura andar vuštaripe džikaj rat ando paruvde vremja ta površini; e nesreći, o gorivo ta e rotengero xasaripe nakhen; e minuti le servisosko parko ginaven pe tuke; e finali pozicia gindolpe pale 15 simulime ekipažura.
- **Foto modo** — P phuri kamera (e strelki le mukhen), H sikavel vaj garuvel o HUD, C garuvel jekh PNG (`turbocursa_photo_N.png`; ando brauzeri tardelpe).
- **Komandi** — tastatura, touch butonura, gamepad ando brauzeri (stikura vaj d-pad vođin, RT/A gaz, LT/B frana, X turbo, Start enter, Select palpale, LB/RB vitese, Y manuali) ta vođipe le shaneskere pe telefonura (o buton ⟲).
- **Asekibilitate** — filtri vaš e kalor-korre (`--colorblind protan|deutan|tritan|contrast`), ažutori save rakhen e kurbi, centrin e mašina ta nežnin e zidura (`--assist 1..3`), jekh blaga modo (`--slow 70` = 70% maxima zurali) ta jekh baro interfejso (`--large`).
- **Zumi** — procedurali motoro le vitesenca, balval, brišind, rakhlo, bara brišindos, sireni, rogura le vozonengere, ledo, jekh bipi vaš o gorivo, jekh xasardo motoro ta e džuvljengere glasura.
- **Etapo-kerutno ta kodura** — `--design` (web: `?mode=design`): alos o seme, modo, vozilo, nivelo, vremja, površina, vaxt, e štar peizaži, sar kurbo ta bardo si o drom ta sode lungo; jekh dijagrama sikavel o drom anglal. Sako etapo si les jekh cino kodo `TCS1-…` kontrolisardo pale ramomi greši: vođin les le `--code CODE` vaj `?code=CODE`; deš-ta-duj izabrime etapura le fiksne planonenca: `--showcase` ramol len, `--showcase N` vođel jekh; ando web build dab L te sikaves les ta te kopiin jekh link.
- **Forura ta regule le trafikoske** — sako etapo nakhel prekal forura bulevardonenca ta uličenca: fasadi, trotoara, pješačke nakhipe, semafori (zeleno, žolto, lolo), pešaki ta jekh limito le zurales. O nakhipe pe lolo, o zurales vođipe vaj te na mukhes drom jekhe pešakoske bolavel e policia (pe Lokho jekh globa kerel vaxt); te marel jekh pešako kerel vaxt ta nesreći.
- **O odgovorno vođipe pekel** — te ačhes pe lolo, te mukhes drom, te rakhes o limito ta te nakhes jekh foro bi greši del punkti, vaxt ta jekh multiplikatoro džikaj x3 («GOOD DRIVER», «CLEAN CITY»); sako greši pale kerel e serija. Te mukhes jekh ambulanca vaj jekh požarno mašina te nakhel le sirenaha ankerdi, ponovo pekel, te phandes la si greši.
- **Gužvi, obilaznici ta RadarMap** — nesave etapura si len jekh gužva: jekh ačhardi kolona jekhe xasaripaske drumeha prekal save šaj te nakhes (te đes ande lende si nesreći). Jekh nikipe ando drom ki dešni angla e gužva ladel pe jekh slobodno ulica; o RadarMap le direkcia opre ando HUD sikavel o drom anglal, o forura, e gužva ando lolo, o obilazniko ando zeleno, e semafori ta o vaxt te nakhes e gužva pe o bare drom paše o ikljipe.
- **Spešno vozila ta helikopterura** — ambulance ta požarne mašini nakhen e svetlenca so svetin; jekh mesto le nesrećako (jekh helikopteri so ačhel pe drom kana avel pašes, jekh ambulanca ta jekh požarno mašina) phandel e dešni trak ta mukhel e čhavi phuri; jekh helikopteri le trafikoske phirel opral o forura ta e gužvi.
- **Speciali vozila pe drom ta ando nebo** — 29 klasi xalen o trafiko: ambulanca, požarno mašina, snežni plug, vučna služba, buti pe drom, mašina vaš te čistines, furgono le parenge, školsko autobuzo, taksi, armijako kamiono, sladoledesko furgono, traktoro, kamiono le bokolenge, gradesko autobuzo, cisterna le goriveske, betoniera, poštako furgono, limuzina, kamper ta kurirsko motocikla, ta ešta aviona (putničko avion, biplan le bannerosa, balono, vazdušni brodo, drono le dostavako, borbena aviona, paraglajder, vazdušna ambulanca, UFO) save thon sijaja pe drom ta ni kana na thaden pe tute. Sako si les peskero dikhipe ta peskero zumi.
- **Misii, poligono, parkingi** — lel jekh paketo vaj jekh putniko ta del les ando kutiko angla so xal o orologio; o drom si les jekh poligono (zbrka, slalom gerdani, jekh rampa) ta parkingi sikavde le kapijenca, sako del jekh bonuso.
- **Ogradime službene vozila** — policiako mašina (10 čisto forura), ambulanca (8 dostave), požarno mašina (3 dilesko pokušaja ta 4 bonusi le poligonoskere vaj le parkingoskere), helikopteri (o aver trin ta 7 dilesko pokušaja). Šaj te phagen e regule le trafikoske, o trafiko del lenge drom, ta o helikopteri phirel opral o trafiko ta ačhel kana si pe cino.
- **Događaji ta ekstre** — šampionati le 7, 10 vaj 15 etapurenge ta o tour le oxto etapurenge pe jekh them (`--champ`, `--tour`, kodo `TCC1-…`); jekh kurkeskero pokušaj jekhe paruvde modifikatoroha (`--weekly`); import ta eksport le duxonengo (`--ghost`, `--ghost-export`); jekh dikhlo paket le 8–16 protivnikonenge jekhe gridosa, obrnuto gridosa ta kvalifikaciako kruzo (`--pack`, `--inverted`, `--qualify`); 3–4 khelutne ekrano ando cuke le CPU-eha (`--players`); phandipe le drumengo (cino pe čhavi, šukar pe dešni) le helikopteroha so sikavel o drom; jekh ikalipe le policiako mašinaha; jekh lanco ovrinipe so keres 200 džikaj 2000; jekh garaž kaj e parale cinen oprevilipe (`--garage`, `--buy`); stilura muzikake, mph, rasporedi le tasturengo ta garude kodura le bojengo (`--music`, `--mph`, `--keys`, `--secret`); sireni vaš e policiako mašina, ambulanca ta požarno mašina. Sa kava šaj te thos pe e **EXTRAS** pagina le start ekranoskiri (Backspace pe o ekrano le vozilosko). Jekh kodosko polje othe (⌨ ando brauzeri) lel jekh šampionato, etapo, duxo, bojengo vorba, DAILY vaj WEEKLY.
- **Deš-ta-duj sikavde etapura** — Izabrime etapura jekhe fiksne planoneha, vremjaha ta vaxteha le dilesko: ramon len le --showcase, vođin jekh le --showcase N, vaj phuter o web build le ?showcase=N.

## Sar paruvelpe, pheno čačes

Paruvdam e TURBOCURSA ando Novembro 2026 le open-source ta komercijalne pseudo-3D cursenca so rodam. O faktura avenpe andar publika pagini; e sudura si amare, ta sar amen ramosardam o kodo, genen len adale gindoha.

- Kaj nilal: MIT licenca ta naj resursi andar aver khelipa (Cannonball kamel e originale ROM-ura ta lakiri libretro koda naj komercijalo; javascript-racer si jekh cino tutorialo), jekh kodo vaš desktop ta brauzeri, 8 čhiba, jekh binaro le 2,5 MB ta 200 automatika testura.
- Pe modi si pe jekh nivelo le komercijalne retro cursenca: karijera, šampionati, tourura pe themura, dilesko ta kurkeskero pokušaji, rali, 3–4 khelutne ekrano ando cuke, duxa, jekh etapo-kerutno ta deš-ta-duj izabrime etapura.
- Kaj xasarel: piktura ta art. O bazno imaž si 640×400 baripe ta e vozila si cine formi, dur le slipstream-eskero šukaripe vaj le 4K dikhipe le Horizon Chase.
- Kaj xasarel: dokazi. Jekh autoro ta jekh angluno izlazipe ando Novembro 2026, bi avre testerura, a e komercijalne khelipa si len milen vaj hazaron gindura le khelutnengere ta bersa tuning.
- Kaj xasarel: etapura ta muzika. O maj but etapura kerenpe andar jekh seme, a e komercijalne nava del deš-ta-bute ćerde-pe-vas trase ta komponisarde muzike; amari si sintetizime ta ni kana ni ašunda pe čačune zumi.
- Naj phandlo le nijekh komercijalone khelipasa vaj markasa, ta ni jekh kodo, resurso vaj marka ni kopisardape.

O audit vaš e versia 1.20.0 kerda testurja le dušmanutne unose pe sako etapo ta sako klasa vozilo ta arakhlas duj čače greši: jekh dikhipe maj cino le 16×10 pikselendar phagelas o renderer, ta jekh NaN pozicia le sirenaki šaj phagelas o stereo mikso. Duj si phende ta si pokrime le testurenca.

Kontribucia: dikh CONTRIBUTING.md (regule le clean-room; playtest ta phure-Linux raporti si kamle). Licence le zavisimostenge: THIRD_PARTY_LICENSES.md.

## Ogradipe

- O WebAssembly build ta o nativo audio ikljipe (`--features audio`, cpal) našti keren ni testin pe e ramipaskiri sredina; e logika so len maladyol si pokrime testurenca. O sintetizime zumi si kontrolisardo brojenca, na pe kan.
- E trase kerenpe: o teško paruvel pe seme (jekh bot pe 70% gaz ahtinel 60 andar 60 etapura, pe 55% ti 60 andar 60, ali samo 0,6 s ačhardo).
- Naj kopia le nijekh komercijalone khelipasko ta naj phandlo le jekhe.
- Zuripe: pe e ramipaskiri mašina jekh nativo release build lel 13 ms pe frame (99-to percentil 23 ms), ta e maj sporo mašini šaj te džan tele le 60 fps; o brauzeri build naj mereno.
- Themura: 196 si ande (e 193 UN phralipe plus o Vatikano, Palestina ta Tajvano); e bandera kalora pe e mašini si aproksimative ta e themengere nava ando menija si samo ando English (o web selektori le mašinengo kerel xasnaipe le brauzereskere peskere paruvde nava).
- Karijera: e protivniki simulinpe andar o referencako vaxt le autopilotoskero. O kurbo le teško si kontrolisardo sintetikane vođitorenca (o par tempo ginavel e bronzo nacionali kupa, xasarel e diamanto Lumaski Kupa), na čače khelutnenca, ta e brauzereskiri karijera pagina si testisardi samo pe jekh stubed motoro.
- E nivelurja le teško, e 19 klasi vozilo, e pedepsi ta e bonusi si balansisarde samo simulime vođitorenca ta automatika testurenca, na čače khelutnenca; e kompromisi si verovatne, na tunirime. E vozilosko sprajtura si cine piksel crtinde, ta o kontrolna thanoskero banner ačhel pe «+30» pe sako nivelo.
- O brauzeri build vođisarda le čače WebAssembly motoreha samo ando headless Chromium adaj (na pe čače telefonura), o nativo audio ikljipe ni kana ni ašundo pe čačo aparato, ta e nativo gamepad podrška (Linux `/dev/input/js0`) si testisardi samo prekal lakoro dekoderi, na fizikane pad-eha; e avre sistemi naj len ješ nativo gamepad.
- O balanso le goriveskero, le policiako, le džuvljengo, le nesrećango ta le ralisko protivnikonengo si kontrolisardo samo simulime vođitorenca, na čače khelutnenca.
- E regule le forurengo, le gužvengo, le obilaznikonengo ta le spešne vozilongo si balansisarde ta testisarde samo simulime vođitorenca, na čače khelutnenca.
- O balanso le misiengo, le poligonoskero ta le parkingoskero ta e pragura le ogradipaskere si tunirime samo simulime vođitorenca, na čače khelutnenca.
- E neve događaji ta ekstre si testisarde samo simulime vođitorenca ta automatika kontrolenca: o zumi (stilura muzikake, sireni) naj ašundo, ništa naj probime pe fizikano gamepad vaj telefono, o balanso naj kheldo čače manušenca, ta online lidrbordi naj ande, vašoda so kamen servero.
- E deš-ta-duj sikavde etapura si paruvde pe armiko, ali ni kodo avere sar o autoro naj khelde len. O paruvipe aver khelipenca avel pe publika web pagini genime ando Novembro 2026 ta pe amare peskere testura: ni kheldam e komercijalne nava.

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafika
640x400 softveroski renderer (naj GPU, naj zavisimosti): drom projektisardo pe segmenturi, paralaks nebo le khamesa/čhonutesa,
čeralja, kalo ta rodura; atmosferiko magla; aditivo svetlo (lampi, LED pale-svetla, turbo plamba);
partikli (praho, iskri, plambi); post pipeline ando `src/fx.rs`: radijalo zurales mutnjenje, bloom, kromatika
aberacia, vinjeta, ACES tonemapping, grading pe biomo, filmsko zrno.
`cargo run --release --example bench` ramol o kosto le frame.

## Fraktalikano kerdipe (`src/fractal.rs`)
Sa kava avel andar o seme le etaposkero ando startipe (naj resursi):
- periodiko value noise, fBm ta ridged multifraktali;
- rekursive phandle kaštura (listenge, igelake granici le jekhe-pe-avereske tuliblenca, naga kaštura), angle renderisarde
  ande mip-mapped sprajtura; fBm-eha paruvde svetlime bara;
- Mandelbrot lente (nežno rangosaripe) sar kontrolna thanoskere bannera;
- domain-warped fBm nebuloza, fBm kala, fBm aurora zavesi, ridged planinake rodura le ningimaske kapaonenca;
- o drom korkoro: kurbi, kodra ta o tonosi le phuvjakoro si fBm uzorkura, ta sako pale probipe si nevo trasa.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` renderisarel o angluno kontrolna thanoskero banner.

## Modi, zumi, semenura
- **Versus (2 khelutne, ekrano ando duj):** `cargo run --release --features native --bin turbo -- --versus`
  K1 strelki + Space (turbo), K2 WASD + zuralo Shift. O isto etapo vaš duj; o angluno ando kraj ginavel. Web: `?versus`.
- **Dilesko etapo:** `-- --daily` (vaj web `?daily`): o isto seme vaš sako manuš pe jekh UTC džives. `--seed N` / `?seed=N` vaš jekh fiksno.
- **Zumi:** sa procedurali (`src/audio.rs`): modelo le motoreskero vitesenca, balval, avri-drom gromoto, turbo šišipe, nesreći /
  kontrolna thana / kraj efektura, generativo muzika (skala pe biomo, tempo phirel e zuralea). Ando brauzeri startuil pe
  e angluni dabipe le tasturako vaj touch (M = bi zuma). Nativo ikljipe: `--features audio` (cpal; kamel ALSA dev file pe Linux).
  `cargo run --release --bin dump -- frames 1` ramol ti `frames/audio.wav` andar o bot kruzo.
- Resursi (fraktalikane kaštura, nebosko teksturi, Mandelbrot bannera) kerenpe jekh drom, paralelno, ta garuvenpe vaš pale probi.
