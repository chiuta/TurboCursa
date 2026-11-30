[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Versioni: 1.20.1 · Përditësuar së fundi: 2026-11-22

## Çfarë është

TURBOCURSA është një lojë garash arkade pseudo-3D, e shkruar në Rust sipas parimit "clean-room": motor, art, muzikë dhe emër origjinal, pa asnjë kod, burim grafik apo markë tregtare nga ndonjë lojë ekzistuese. Gjithçka që shihni dhe dëgjoni gjenerohet nga një farë (seed): pemë fraktale, shkëmbinj, re, mjegullnaja, aurora dhe banderolat e pikave të kontrollit me Mandelbrot, si dhe një muzikë procedurale dhe zëri i motorit. Biblioteka bazë nuk ka varësi gjatë ekzekutimit.

Nëntëmbëdhjetë peizazhe të gjeneruara: pyll, shkretëtirë, muzg, pemë-botë kolosale që kurorat i fshehin në re, mesa të kuqe të shtresëzuara, ishuj lundrues me ujëvara dhe një planet me unaza, një liqen-pasqyrë nën dy hëna, një tundër me aurorë dhe borë që bie, një vullkan me damarë llave, një shtyllë tymi fraktal dhe rrufe rekursive, një humnerë e ndriçuar nga dielli me koralë dhe alga, një kozmos me mjegullnajë të bashkësisë Julia dhe një rrugë ylberi, një kala neoni me piramida Sierpinski dhe blloqe Menger, dhe një xhungël me micel që shkëlqen. Çdo etapë lidh një peizazh klasik dhe tre më të rinj në një renditje të rastësishme nga fara. Gjashtë botë të tjera, të mundshme dhe të pamundshme: një botë e përmbysur me një varg të dytë malesh që varet nga qielli, një shkretëtirë prizmatike nën breza spektralë aurore, një botë mekanike me ingranazhe gjigante që rrotullohen, një det resh, një vrimë e zezë me një unazë akrecioni të lenduar nga graviteti dhe një kanion fraktal me shtresa me vija.

## Përdorimi

- Native: `cargo run --release --features native --bin turbo` (shtoni `--versus` për 2 lojtarë, `--daily` për etapën e ditës, `--seed N` për një etapë të fiksuar, `--lang xx` për gjuhën).
- Uebi: `./build_web.sh` prodhon një skedar të vetëm offline `dist/turbocursa.html` (kontrolle me prekje, zgjedhës gjuhe, rekordi personal). Parametrat: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Kontrollet: shigjetat ose WASD, Space = turbo, Enter = riprovo, M = heshtje. Lojtari 2: WASD + Left Shift.
- Ndërfaqja dhe dokumentacioni: anglisht, Română, Français, Italiano, Español, Português, Deutsch, Magyar. Teksti brenda lojës përdor një font me piksele; theksat vizatohen si shenjë mbi shkronjë.
- Mënyrat: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (garo me një rival kompjuterik), `--versus` (2 lojtarë); uebi: `?mode=NAME`. Karriera: `--career` (divizione, liga dhe kupa, e ruajtur)
- Demo: `--demo` lejon një pilot me IA të drejtojë çdo mënyrë në çdo vështirësi, etapë pas etape (makina e demos është e mbrojtur dhe nuk harxhon karburant; asgjë nuk ruhet)
- Pauza: `Esc` ndalon një etapë që po zhvillohet (Esc vazhdon, Enter rinis); loja ndalet edhe kur dritarja humbet fokusin. `--calm` (ose cilësimi i sistemit për lëvizje të reduktuar në shfletues) heq dridhjen e ekranit dhe zbut vezullimet; `--help` dhe `--version` listojnë opsionet.

## Mënyrat e lojës

- **Fushata** — Fito kohën përmes katër peizazheve të gjeneruara; pikat e kontrollit shtojnë kohë.
- **Kundër kohës** — Pa trafik, ora numëron përpara: mbaro sa më shpejt që të mundesh.
- **Pafund** — Xhiro pa mbarim: çdo xhiro është një etapë krejt e re e gjeneruar, +25 s për secilën.
- **Ora e pikut** — Trafik trefish; çdo parakalim të fiton 0,8 sekonda.
- **Gjuetia e sferave** — Ndiq gjurmët fraktale të sferave që rrjedhin; secila shton kohë dhe kombo.
- **Slalom me unaza** — Kalo përmes unazave: çdo kalim ngre shumëzuesin e komboit, një humbje kushton një sekondë.
- **Kthim mbrapsht** — Drejtimi kthehet në pasqyrën e vet për gjashtë sekonda në çdo katërmbëdhjetë.
- **Terr** — Errësirë: shihet vetëm koni i fenerëve, peizazhi është vetëm një thashethem.
- **Zen** — Pa orë, pa trafik, pa përplasje: thjesht drejto nëpër peizazhe të pafundme.
- **Kundër kompjuterit** — Garo me një rival të drejtuar nga kompjuteri në të njëjtën etapë, ekran i ndarë.
- **2 lojtarë** — Dy njerëz, një etapë, ekran i ndarë: fiton ai që arrin i pari në fund.

## Karriera

Nisni me `--career` (uebi: `?mode=career`). Përparimi ruhet automatikisht (skedari `~/.turbocursa_career` në native, `localStorage` në shfletues).
- **Divizionet** — Bronz, Argjend, Ar, Platin, Diamant. Çdo sezon është një ligë me gjashtë xhiro me 12 pilotë: tre të parët ngjiten, tre të fundit zbresin; kampioni i Diamantit fiton një ftesë për Kupën e Botës.
- **Kupa me raunde eliminuese** — Koha juaj e xhiros krahasohet me rivalë të simuluar, forca e të cilëve rritet me kupën dhe divizionin; më të ngadaltët eliminohen në çdo raund (16 → 8 → 4 → finale në një kupë kombëtare; deri në 32 → 24 → 16 → 8 → 4 → finale në Kupën e Botës).
- **Kualifikime të shumëfishta** — Dy mundësi *repechage* për çdo kupë: nëse eliminoheni, më të mirët e eliminuar garojnë përsëri dhe dy të parët kthehen.
- **Shkallëzimi** — Arrini në finalen e **kupës suaj kombëtare** për t'u kualifikuar në **kupën tuaj kontinentale**; arrini në finalen e saj për **kupën ndërkontinentale**; arrini në atë finale për **Kupën e Botës**.
- **Çdo vend** — 196 vende në gjashtë kontinente; mund të hyni edhe në kupën kombëtare të çdo vendi tjetër (kupa mikpritëse) dhe të mblidhni një trofe për secilën në vitrinën e trofeve.
- **Renditjet** — një renditje botërore me 300 pilotë plus ju, një renditje e kombeve, tabela e ligës dhe statistikat tuaja.

## Makinat e vendeve

Çdo vend ka makinën e vet të garës: një ngjyrosje e lyer me ngjyrat e tij kombëtare (të përafërta, art origjinal) me një targë dhe një profil drejtimi (shpejtësia maksimale, nxitimi, ngjitja, 2-4 ngarkesa turbo). Profili është një buxhet me shumë zero, kështu që asnjë vend nuk ka një makinë rreptësisht më të mirë. Zgjidheni me `--car RO` (ose `--car random`), `?car=RO` në ueb, ose shfletoni të gjitha në Garazhin e karrierës; në karrierë përdoret automatikisht makina e vendit tuaj.

## Vështirësia, mjetet, pengesat dhe bonuset

- **5 nivele vështirësie** — Lehtë, Normal, Vështirë, Ekspert, Çmendur: ato shkallëzojnë orën fillestare dhe bonuset e pikave të kontrollit (×2,0 … ×1,6), sasinë dhe shpejtësinë e trafikut, sa pengesa dhe bonuse ka në rrugë dhe sa shpejtësi kushton një përplasje. Në mënyrën e karrierës niveli i bën edhe rivalët e simuluar më të fortë ose më të dobët.
- **19 klasa mjetesh** për makinën tuaj: makinë sportive, sedan, mikromakinë qyteti, kamion, gjysmërimorkio (TIR), motorroler, motor, triçikël, tuk-tuk, kuad, bagi, makinë formule, makinë rally, pikap, furgon, autobus, traktor, limuzinë dhe kamion-përbindësh. Secili ruan ngjyrosjen dhe profilin e drejtimit të vendit dhe shton kompromisin e vet: shpejtësi maksimale, nxitim, ngjitje, gjerësi, qëndrueshmëri ndaj përplasjeve dhe orë. Mjetet dyrrotëshe janë të ngushta, të shkathëta dhe të brishta; autobusët, traktorët dhe kamionët-përbindësha janë të gjerë dhe të fortë; makina e formulës është më e shpejta dhe më e brishta.
- **Trafik i përzier**: makina, mikromakina, kamionë, gjysmërimorkio, autobusë, traktorë, motorë dhe triçikla; sa më i lartë niveli, aq më shumë mjete të rënda.
- **Në rrugë**: pengesa (koni, njolla vaji, barriera, gropa, pellgje, baltë) dhe bonuse (+4 s, ngarkesë shtesë turbo, rritje shpejtësie, mburojë, monedha, ngrirje e trafikut, pikë ×2). Efektet aktive shfaqen si shirita me ngjyra nën orë.
- **Ekrani i zgjedhjes** në fillim të çdo loje: ← → mjeti, ↑ ↓ vështirësia, Enter për të nisur, Backspace për t'u kthyer tek ai. `--class` / `--level` / `--nopick` (native) ose `?class=…&level=…` / dy zgjedhësit (uebi) e anashkalojnë; në mënyrën e karrierës përdorni rreshtat *Difficulty* / *Vehicle* të qendrës.

## Bota, sistemet dhe mjetet

- **Moti dhe sipërfaqet** — 11 lloje moti (i kthjellët, shi, stuhi, mjegull, borë, stuhi bore, stuhi rëre, breshër, akull i zi, vapë, rënie hiri) dhe 6 sipërfaqe (asfalt, liqen i ngrirë, kripore, fushë llave, duna, moçal) ndryshojnë ngjitjen, dukshmërinë dhe pamjen; lëreni në Auto ose zgjidhni (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Dita dhe nata** — agim, ditë, muzg ose natë (`--time`, `?time=`), me fenerë, yje dhe bulkthi.
- **Jeta buzë rrugës** — ura, tunele, viadukte dhe qafa malore; kalime hekurudhore me trena; kafshë që enden; rampa dhe pllaka përshpejtimi; polici që ndjek shpejtësitarët (kapja do të thotë s'kualifikim).
- **Karburanti dhe dëmtimet** — karburanti shteron dhe pikat e furnizimit e mbushin; përplasjet dëmtojnë trupin dhe motorin (më pak shpejtësi maksimale, nxitim më i ngadaltë, drejtim më i lirshëm) dhe pikat e furnizimit i riparojnë.
- **Marshet, gomat dhe rregullimi** — kuti shpejtësish automatike ose manuale (E / Q ndërron marshin, T ndërron mënyrën); goma rruge, shiu, bore dhe jashtë rruge dhe katër rregullime (i ekuilibruar, sprint, forcë shtypëse, ekonomik): `--tyre`, `--setup`.
- **Grada 0–999 dhe loja e përgjegjshme** — grada rritet me përvojën dhe shkallëzon vështirësinë (`--rank N` për ta zëvendësuar); numërohet një varg ditësh, një kujtesë sugjeron pushim pas një seance të gjatë dhe një njoftim thotë kur mjafton për sot.
- **Distinktivë dhe koleksione** — 25 distinktivë dhe një koleksion klasash, motesh, sipërfaqesh, kohësh të ditës dhe vendesh të drejtuara.
- **Sfida e përditshme** — `--daily` / `?daily`: e njëjta etapë, mjet dhe kushte për të gjithë, me një kod të shkurtër rezultati për krahasim.
- **Fantazma** — xhiroja juaj më e mirë në një etapë riprodhohet si një fantazmë cian me diferencën e kohës (ruhet në `~/.turbocursa_ghost_*` ose `localStorage`; më e mira në një farë të fiksuar ose në etapën e ditës).
- **Rally** — `--rally` / `?mode=rally`: pesë etapa nga agimi në natë me mot dhe sipërfaqe që ndryshojnë; dëmtimet, karburanti dhe konsumi i gomave bartën; minutat në parkun e shërbimit llogariten kundër jush; pozicioni përfundimtar llogaritet kundër 15 ekuipazheve të simuluara.
- **Mënyra fotografike** — P kamerë e lirë (shigjetat e lëvizin), H shfaq ose fsheh HUD-in, C ruan një PNG (`turbocursa_photo_N.png`; në shfletues shkarkohet).
- **Kontrollet** — tastierë, butona me prekje, gamepad në shfletues (shkopinjtë ose d-pad drejtojnë, RT/A gaz, LT/B frenë, X turbo, Start hyr, Select kthehu, LB/RB marshet, Y manual) dhe drejtim me anim në telefona (butoni ⟲).
- **Aksesueshmëria** — filtra për daltonizmin (`--colorblind protan|deutan|tritan|contrast`), ndihma që mbajnë kthesat, ripozicionojnë makinën në qendër dhe zbusin muret (`--assist 1..3`), një mënyrë e ngadaltë (`--slow 70` = 70% e shpejtësisë maksimale) dhe një ndërfaqe e madhe (`--large`).
- **Zëri** — motor procedural me marshe, erë, shi, stuhi, breshër, sirena, bori trenash, akull, një bip paralajmërues karburanti, një motor i dëmtuar dhe thirrje kafshësh.
- **Dizajneri i etapave dhe kodet** — `--design` (uebi: `?mode=design`): zgjidhni farën, mënyrën, mjetin, nivelin, motin, sipërfaqen, kohën, katër peizazhet, sa me kthesa dhe kodra është rruga dhe sa e gjatë; një grafik e parashikon rrugën. Çdo etapë ka një kod të shkurtër me kontroll gabimesh shkrimi `TCS1-…`: drejtojeni me `--code CODE` ose `?code=CODE`; dymbëdhjetë etapa të zgjedhura me plan të fiksuar: `--showcase` i liston, `--showcase N` drejton një; në versionin e uebit shtypni L për ta shfaqur dhe kopjuar një lidhje.
- **Qytetet dhe rregullat e trafikut** — çdo etapë kalon nëpër qytete me bulevarde dhe rrugë: fasada, trotuare, kalime këmbësorësh, semaforë (jeshil, i verdhë, i kuq), këmbësorë dhe një kufi shpejtësie. Kalimi me të kuqe, tejkalimi i shpejtësisë ose mosleshimi i kalimit këmbësorit thërret policinë (në Lehtë një gjobë kushton kohë në vend të kësaj); goditja e një këmbësori kushton kohë dhe dëm.
- **Vozitja e përgjegjshme paguan** — ndalimi në të kuqe, lënia e përparësisë, mbajtja e kufirit dhe kalimi i një qyteti pa shkelje fitojnë pikë, kohë dhe një shumëzues deri në x3 ("GOOD DRIVER", "CLEAN CITY"); çdo shkelje e rivendos vargun. Lejimi që një ambulancë ose zjarrfikëse të parakalojë me sirenë ndezur paguan gjithashtu, bllokimi i saj është shkelje.
- **Bllokimet, devijimet dhe RadarMap** — disa etapa kanë një bllokim trafiku: një radhë e ndalur me një hapësirë me kthesa nga e cila mund të kalosh ngadalë (hyrja në të është përplasje). Një rrugë dalëse djathtas përpara bllokimit të çon në një rrugë të lirë; RadarMap me orientim përpara në HUD tregon rrugën përpara, qytetet, bllokimin me të kuqe, devijimin me jeshile, semaforët dhe kohën për të kaluar bllokimin në rrugën kryesore kundrejt daljes.
- **Mjetet e urgjencës dhe helikopterët** — ambulancat dhe zjarrfikëset parakalojnë me drita që vezullojnë; një vend aksidenti (një helikopter që ulet në rrugë kur i afroheni, një ambulancë dhe një zjarrfikëse) bllokon korsinë e djathtë dhe lë të hapur të majtën; një helikopter trafiku qëndron mbi qytetet dhe bllokimet.
- **Mjete speciale në rrugë dhe në qiell** — 29 lloje ndajnë trafikun: ambulancë, zjarrfikëse, plug bore, mjet tërheqës, punime rrugore, fshesë rruge, furgon parash, autobus shkollor, taksi, kamion ushtarak, furgon akulloreje, traktor, kamion plehrash, autobus qyteti, cisternë karburanti, përzierëse betoni, furgon poste, limuzinë, kamper dhe motor korrieri, plus nëntë avionë (avion linje, biplan me banderolë, balonë me ajër të ngrohtë, aerostat, dron dorëzimi, avionë luftarakë, parapendio, ambulancë ajrore, UFO) që hedhin hije në rrugë dhe nuk përplasen kurrë me ju. Secili ka pamjen dhe zërin e vet.
- **Misione, poligon, parkim** — merrni një pako ose një pasagjer dhe dorëzojeni në pllatformë para se të mbarojë ora; rruga ka një poligon (pjerrësi, unaza slalomi, një rampë) dhe parkingje të njoftuara nga portale, secili duke paguar një bonus.
- **Mjete shërbimi që hapen** — makinë policie (10 qytete pa shkelje), ambulancë (8 dorëzime), zjarrfikëse (3 sfida ditore dhe 4 bonuse poligoni ose parkimi), helikopter (tre të tjerat plus 7 sfida ditore). Ato mund të shkelin rregullat e trafikut, trafiku u lë përparësi dhe helikopteri fluturon mbi trafikun dhe ulet kur është i ngadaltë.
- **Ngjarje dhe shtesa** — kampionate me 7, 10 ose 15 etapa dhe turneu tetë-etapësh i një vendi (`--champ`, `--tour`, kodi `TCC1-…`); një sfidë javore me një modifikues që ndryshon (`--weekly`); importim dhe eksportim fantazmash (`--ghost`, `--ghost-export`); një pako e dukshme me 8–16 rivalë me grilë nisjeje, grilë të përmbysur dhe xhiro kualifikuese (`--pack`, `--inverted`, `--qualify`); ekran i ndarë për 3–4 lojtarë me plotësim nga kompjuteri (`--players`); degëzime rruge (e shpejtë majtas, piktoreske djathtas) me helikopterin që tregon rrugën; një ndjekje me makinën e policisë; një zinxhir parakalimesh me vlerë nga 200 deri në 2000; një garazh ku monedhat blejnë përmirësime (`--garage`, `--buy`); stile muzikore, mph, plane tastiere dhe kode sekrete ngjyrosjeje (`--music`, `--mph`, `--keys`, `--secret`); sirena për makinën e policisë, ambulancën dhe zjarrfikësen. E gjithë kjo mund të caktohet në faqen **EXTRAS** të ekranit të nisjes (Backspace në ekranin e mjetit). Një fushë kodi aty (⌨ në shfletues) pranon një kampionat, etapë, fantazmë, fjalë ngjyrosjeje, DAILY ose WEEKLY.
- **Dymbëdhjetë etapa vitrinë** — Etapa të zgjedhura me plan, mot dhe kohë të ditës të fiksuar: listojini me --showcase, drejtoni një me --showcase N, ose hapni versionin e uebit me ?showcase=N.

## Si krahasohet, sinqerisht

E krahasuam TURBOCURSA-n në nëntor 2026 me lojërat e garave pseudo-3D me burim të hapur dhe tregtare që mundëm të gjenim. Faktet vijnë nga faqe publike; gjykimet janë tonat dhe, meqë e kemi shkruar vetë kodin, lexojini duke e pasur këtë parasysh.

- Ku fiton: licencë MIT dhe asnjë burim nga ndonjë lojë tjetër (Cannonball kërkon ROM-et origjinale dhe bërthama e tij libretro është jotregtare; javascript-racer është një tutorial i vogël), një bazë kodi për desktop dhe shfletues, 8 gjuhë, një binar rreth 2,5 MB dhe rreth 200 teste të automatizuara.
- Në mënyra është në nivel me lojërat tregtare retro të garave: karrierë, kampionate, turne vendesh, sfida ditore dhe javore, rally, ekran i ndarë për 3–4 lojtarë, fantazma, një dizajner etapash dhe dymbëdhjetë etapa të zgjedhura.
- Ku humbet: imazhi dhe arti. Imazhi bazë është 640×400 i zmadhuar dhe mjetet janë forma të thjeshta, larg përsosmërisë së Slipstream ose pamjes 4K të Horizon Chase.
- Ku humbet: prova. Një autor dhe një botim i parë në nëntor 2026, pa testues të jashtëm, ndërsa lojërat tregtare kanë mijëra vlerësime lojtarësh dhe vite rregullimi.
- Ku humbet: etapat dhe muzika. Shumica e etapave gjenerohen nga një farë, ndërsa titujt tregtarë ofrojnë dhjetëra pista të projektuara me dorë dhe muzikë të kompozuar; e jona është e sintetizuar dhe nuk është dëgjuar kurrë në altoparlantë realë.
- Nuk është i lidhur me asnjë lojë ose markë tregtare dhe nuk është kopjuar kod, burim grafik apo markë tregtare.

Auditimi për versionin 1.20.0 ekzekutoi teste me të dhëna armiqësore mbi çdo etapë dhe klasë mjeti dhe gjeti dy defekte të vërteta: një pamje më e vogël se 16×10 piksele e rrëzonte vizatuesin dhe një pozicion NaN i sirenës mund të prishte përzierjen stereo. Të dyja janë rregulluar dhe mbulohen nga teste.

Kontributi: shihni CONTRIBUTING.md (rregullat clean-room; raportet e testimit të lojës dhe të Linux-it të vjetër mirëpriten). Licencat e varësive: THIRD_PARTY_LICENSES.md.

## Kufizimet

- Versioni WebAssembly dhe dalja native e zërit (`--features audio`, cpal) nuk mund të ndërtoheshin ose testoheshin në mjedisin e autorit; logjika që ato mbështjellin mbulohet nga teste. Zëri i sintetizuar është kontrolluar numerikisht, jo me vesh.
- Pistat gjenerohen: vështirësia ndryshon sipas farës (një bot me 70% gaz përfundon 60 nga 60 etapat, me 55% gjithashtu 60 nga 60, por me vetëm 0,6 s rezervë).
- Nuk është kopje e asnjë loje tregtare dhe nuk është i lidhur me asnjë të tillë.
- Shpejtësia: në makinën e autorit një ndërtim native release kërkon rreth 13 ms për kuadër (përqindëshi i 99-të 23 ms), kështu që makinat më të ngadalta mund të bien nën 60 fps; versioni i shfletuesit nuk është matur.
- Vendet: përfshihen 196 (193 anëtarët e OKB-së plus Vatikani, Palestina dhe Tajvani); ngjyrat e flamujve në makina janë të përafërta dhe emrat e vendeve në meny janë vetëm në anglisht (zgjedhësi i makinës në ueb përdor emrat e përkthyer të vetë shfletuesit).
- Karriera: rivalët simulohen nga koha e referencës së autopilotit. Kurba e vështirësisë u kontrollua me pilotë sintetikë (ritmi i barabartë fiton kupën kombëtare të bronzit, humb Kupën e Botës të diamantit), jo me lojtarë realë, dhe faqja e karrierës në shfletues u testua vetëm kundrejt një motori të simuluar.
- Nivelet e vështirësisë, 19 klasat e mjeteve, pengesat dhe bonuset u balancuan vetëm me pilotë të simuluar dhe teste të automatizuara, jo me lojtarë realë; kompromiset janë të besueshme, jo të rregulluara imtësisht. Spriteet e mjeteve janë vizatime të thjeshta me piksele dhe banderola e pikës së kontrollit ende shfaq "+30" në çdo nivel.
- Versioni i uebit u ekzekutua me motorin real WebAssembly vetëm në Chromium pa ekran këtu (jo në telefona realë), dalja native e zërit nuk u dëgjua kurrë në një pajisje reale dhe mbështetja native e gamepad-it (Linux `/dev/input/js0`) u testua vetëm përmes dekoderit të saj, jo me një gamepad fizik; sisteme të tjera nuk kanë ende gamepad native.
- Balanca e karburantit, policisë, kafshëve, dëmtimeve dhe rivalëve të rallyt u kontrollua vetëm me pilotë të simuluar, jo me lojtarë realë.
- Rregullat e qyteteve, bllokimeve, devijimeve dhe mjeteve të urgjencës u balancuan dhe u testuan vetëm me pilotë të simuluar, jo me lojtarë realë.
- Balanca e misioneve, poligonit dhe parkimit dhe pragjet e zhbllokimit u rregulluan vetëm me pilotë të simuluar, jo me lojtarë realë.
- Ngjarjet dhe shtesat e reja u testuan vetëm me pilotë të simuluar dhe kontrolle të automatizuara: zëri (stilet muzikore, sirenat) nuk u dëgjua, asgjë nuk u provua në një gamepad fizik ose telefon, balanca nuk është luajtur nga njerëz realë dhe tabelat e renditjes në linjë nuk përfshihen sepse kërkojnë një server.
- Dymbëdhjetë etapat vitrinë ndryshojnë me qëllim, por askush përveç autorit nuk i ka luajtur. Krahasimi me lojëra të tjera mbështetet në faqe publike uebi të lexuara në nëntor 2026 dhe në testet tona: nuk i luajtëm titujt tregtarë.

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafika
Vizatues softuerik 640x400 (pa GPU, pa varësi): rrugë e projektuar me segmente, qiell paralaks me diell/hënë,
yje, re dhe kreshta; mjegull atmosferike; ndriçim shkëlqyes shtues (llamba, drita LED të pasme, flakë turbo);
grimca (pluhur, shkëndija, flakë); rrjedhë pas-përpunimi në `src/fx.rs`: turbullim radial shpejtësie, bloom, aberacion
kromatik, vinjetë, tonemapping ACES, korrigjim ngjyrash sipas biomit, kokrriza filmi.
`cargo run --release --example bench` printon koston e kuadrit.

## Gjenerimi fraktal (`src/fractal.rs`)
E gjithë kjo nxirret nga fara e etapës gjatë nisjes (pa burime grafike):
- zhurmë periodike vlerash, fBm dhe multifraktale me kreshta;
- pemë rekursive me degëzim (gjethegjerë, halorë me degëza vetëngjashme, pa gjethe), të para-vizatuara
  si sprite me mip-map; shkëmbinj të ndriçuar të trazuar me fBm;
- shirita Mandelbrot (ngjyrosje e butë) si banderola pikash kontrolli;
- mjegullnajë fBm me deformim domeni, re fBm, perde aurore fBm, vargje malesh me kreshta me kapela bore;
- vetë rruga: kthesat, kodrat dhe toni i tokës janë mostra fBm, kështu që çdo riprovim është një pistë e re.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` vizaton banderolën e pikës së parë të kontrollit.

## Mënyrat, zëri, farat
- **Versus (2 lojtarë, ekran i ndarë):** `cargo run --release --features native --bin turbo -- --versus`
  P1 shigjetat + Space (turbo), P2 WASD + Left Shift. E njëjta etapë për të dy; fiton ai që mbërrin i pari. Uebi: `?versus`.
- **Etapa e ditës:** `-- --daily` (ose në ueb `?daily`): e njëjta farë për të gjithë gjatë një dite UTC. `--seed N` / `?seed=N` për një të fiksuar.
- **Zëri:** tërësisht procedural (`src/audio.rs`): model motori me marshe, erë, gjëmim jashtë rruge, fëshfërimë turbo, efekte përplasjeje /
  pike kontrolli / përfundimi, muzikë gjeneruese (shkallë sipas biomit, tempoja ndjek shpejtësinë). Në shfletues fillon
  me shtypjen e parë të tastit ose prekjen (M = heshtje). Riprodhimi native: `--features audio` (cpal; në Linux kërkon skedarët dev të ALSA-s).
  `cargo run --release --bin dump -- frames 1` shkruan gjithashtu `frames/audio.wav` nga ekzekutimi i botit.
- Burimet (pemë fraktale, tekstura qielli, banderola Mandelbrot) gjenerohen një herë, paralelisht, dhe ruhen në cache për riprovimet.
