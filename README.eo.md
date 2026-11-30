[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

# **TURBOCURSA**

Versio: 1.20.1 · Laste ĝisdatigita: 2026-11-22

## Kio ĝi estas

TURBOCURSA estas pseŭdo-3D arkada aŭtovetkurado, verkita en Rust laŭ la "clean-room" metodo: originala motoro, arto, muziko kaj nomo, sen kodo, risurcoj aŭ varmarkoj de iu ekzistanta ludo. Ĉio, kion vi vidas kaj aŭdas, estas generita el semo: fraktalaj arboj, rokoj, nuboj, nebulozoj, aŭroro kaj Mandelbrot-flagoj ĉe kontrolpunktoj, kaj ankaŭ proceda muziko kaj motorsono. La kerna biblioteko ne havas rultempajn dependecojn.

Dek naŭ generitaj pejzaĝoj: arbaro, dezerto, krepusko, kolosaj mondarboj, kies kronoj kaŝiĝas en la nuboj, ruĝaj tavolaj tablomontoj, flosantaj insuloj kun akvofaloj kaj ringoplanedo, spegula lago sub du lunoj, aŭrora tundro kun falanta neĝo, vulkano kun lafaj vejnoj, fraktala fumkolono kaj rekursiva fulmo, sunlumigita abismo kun koraloj kaj fukoj, kosmo kun nebulozo de Julia-aro kaj ĉielarka vojo, neona citadelo el piramidoj de Sierpinski kaj blokoj de Menger, kaj brilanta micelia ĝangalo. Ĉiu etapo ĉenas unu klasikan kaj tri pli novajn pejzaĝojn laŭ semo-difinita ordo. Ankoraŭ ses mondoj, eblaj kaj neeblaj: renversita mondo kun dua montaro pendanta de la ĉielo, prisma dezerto sub spektraj aŭroraj bendoj, horloĝmekanisma mondo de grandegaj turniĝantaj dentradoj, nubomaro, nigra truo kun lensita akreciringo, kaj fraktala kanjono el strieca tavolaro.

## Uzo

- Denaska: `cargo run --release --features native --bin turbo` (aldonu `--versus` por 2 ludantoj, `--daily` por la taga etapo, `--seed N` por fiksita etapo, `--lang xx` por la lingvo).
- Reto: `./build_web.sh` produktas unu senretan dosieron `dist/turbocursa.html` (tuŝaj stir-elementoj, lingvo-elektilo, persona rekordo). Parametroj: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Stirado: sagoj aŭ WASD, Spaco = turbo, Enter = reprovi, M = silentigi. Ludanto 2: WASD + maldekstra Shift.
- Interfaco kaj dokumentaro: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. La teksto en la ludo uzas pikselan tiparon; la supersignoj estas desegnitaj kiel marko super la litero.
- Reĝimoj: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (konkuri kontraŭ komputila rivalo), `--versus` (2 ludantoj); en la reto: `?mode=NAME`. Kariero: `--career` (divizioj, ligoj kaj pokaloj, konservata)
- Demonstraĵo: `--demo` lasas AI-piloton veturi en ĉiu reĝimo je ĉiu malfacilo, etapo post etapo (la demonstra aŭto estas ŝirmita kaj ne uzas fuelon; nenio estas konservata)
- Paŭzo: `Esc` paŭzigas aktivan etapon (Esc daŭrigas, Enter rekomencas); la ludo ankaŭ paŭzas kiam la fenestro perdas fokuson. `--calm` (aŭ la sistema agordo pri redukto de moviĝo en la retumilo) forigas ekranskuadon kaj mildigas ekbrilojn; `--help` kaj `--version` listigas la opciojn.

## Ludreĝimoj

- **Kampanjo** — Venku la horloĝon tra kvar generitaj pejzaĝoj; kontrolpunktoj aldonas tempon.
- **Tempokurso** — Neniu trafiko, la horloĝo kalkulas supren: finu kiel eble plej rapide.
- **Senfina** — Rondoj sen fino: ĉiu rondo estas tute nova generita etapo, +25 s ĉiu.
- **Pinta horo** — Triopa trafiko; ĉiu preterpaso donas al vi 0,8 sekundojn.
- **Serĉo de sferoj** — Sekvu fluantajn fraktalajn spurojn de sferoj; ĉiu aldonas tempon kaj kombinon.
- **Ringa slalomo** — Trapasu la ringojn: ĉiu trapaso altigas la kombo-multiplikon, maltrafo kostas sekundon.
- **Inversigo** — La stirado renversiĝas spegule dum ses sekundoj el ĉiuj dek kvar.
- **Mallumo** — Mallumo: nur la konuso de la reflektoroj videblas, la pejzaĝo estas onidiro.
- **Zen** — Neniu horloĝo, neniu trafiko, neniuj kraŝoj: nur veturu tra senfinaj pejzaĝoj.
- **Kontraŭ CPU** — Konkuru kontraŭ komputile gvidata rivalo sur la sama etapo, dividita ekrano.
- **2 ludantoj** — Du homoj, unu etapo, dividita ekrano: la unua ĉe la celo venkas.

## Kariero

Lanĉu ĝin per `--career` (en la reto: `?mode=career`). La progreso estas konservata aŭtomate (dosiero `~/.turbocursa_career` denaske, `localStorage` en la retumilo).
- **Divizioj** — Bronzo, Arĝento, Oro, Plateno, Diamanto. Ĉiu sezono estas ligo de ses ludotagoj kun 12 ŝoforoj: la unuaj tri supreniras, la lastaj tri malsupreniras; la diamanta ĉampiono gajnas rezervan inviton al la Monda Pokalo.
- **Pokaloj kun elimin-rondoj** — Via rondtempo estas komparata kun simulitaj rivaloj, kies forto kreskas kun la pokalo kaj la divizio; la plej malrapidaj estas eliminitaj en ĉiu rondo (16 → 8 → 4 → finalo en nacia pokalo; ĝis 32 → 24 → 16 → 8 → 4 → finalo en la Monda Pokalo).
- **Multoblaj kvalifikoj** — Du ŝancoj de *repeŝo* (repechage) por pokalo: se vi estas eliminita, la plej bonaj el la eliminitoj konkuras denove kaj la unuaj du revenas.
- **Ŝtuparo** — Atingu la finalon de via **nacia pokalo** por kvalifikiĝi al via **kontinenta pokalo**; atingu ties finalon por la **interkontinenta pokalo**; atingu tiun finalon por la **Monda Pokalo**.
- **Ĉiu lando** — 196 landoj en ses kontinentoj; vi povas ankaŭ aliĝi al la nacia pokalo de iu ajn alia lando (gastaj pokaloj) kaj kolekti trofeon por ĉiu en la trofeoŝranko.
- **Rangotabeloj** — monda rangotabelo de 300 ŝoforoj plus vi, rangotabelo de nacioj, la ligotabelo kaj viaj statistikoj.

## Landaj aŭtoj

Ĉiu lando havas sian propran vetkuran aŭton: livreon pentritan laŭ ĝiaj naciaj koloroj (proksimuma, originala arto) kun numerplato, kaj profilon de veturkonduto (maksimuma rapido, akcelo, tenado, 2-4 turbo-ŝargoj). La profilo estas nulsuma buĝeto, tial neniu lando havas strikte pli bonan aŭton. Elektu ĝin per `--car RO` (aŭ `--car random`), `?car=RO` en la reto, aŭ foliumu ĉiujn en la Garaĝo de la kariero; en la kariero la aŭto de via propra lando estas uzata aŭtomate.

## Malfacilo, veturiloj, obstakloj kaj bonusoj

- **5 malfacilnivelaj** — Facila, Normala, Malfacila, Spertula, Frenezega: ili skalas la komencan horloĝon kaj la bonusojn de kontrolpunktoj (×2,0 … ×1,6), la kvanton kaj rapidon de trafiko, kiom da obstakloj kaj bonusoj kuŝas sur la vojo, kaj kiom da rapido kostas kraŝo. En kariera reĝimo la nivelo ankaŭ igas la simulitajn rivalojn pli fortaj aŭ pli malfortaj.
- **19 veturilklasoj** por via aŭto: sportaŭto, sedano, urba mikroaŭto, kamiono, kamiono kun duonpoŝtvagono (TIR), mopedo, motorciklo, tricikla motorciklo, tuk-tuko, kvadriciklo, bugio, formulaŭto, ralia aŭto, pikapo, kamioneto, buso, traktoro, limuzino kaj monstra kamiono. Ĉiu konservas la livreon kaj veturprofilon de la lando kaj aldonas sian propran kompromison: maksimuma rapido, akcelo, tenado, larĝo, kraŝrezisto kaj horloĝo. Dukoloraj veturiloj estas mallarĝaj, facilmovaj kaj delikataj; busoj, traktoroj kaj monstraj kamionoj estas larĝaj kaj fortikaj; la formulaŭto estas la plej rapida kaj la plej rompiĝema.
- **Miksita trafiko**: aŭtoj, mikroaŭtoj, kamionoj, duonpoŝtvagonoj, busoj, traktoroj, motorcikloj kaj triciklaj motorcikloj; ju pli alta la nivelo, des pli da pezaj veturiloj.
- **Sur la vojo**: obstakloj (konusoj, oleaj makuloj, barilo, truoj, flakoj, koto) kaj bonusoj (+4 s, plia turbo-ŝargo, rapidiga impulso, ŝildo, moneroj, frostiĝo de trafiko, ×2 poentoj). Aktivaj efikoj aperas kiel kolorbendoj sub la horloĝo.
- **Elekta ekrano** komence de ĉiu ludo: ← → veturilo, ↑ ↓ malfacilo, Enter por komenci, Backspace por reiri al ĝi. `--class` / `--level` / `--nopick` (denaske) aŭ `?class=…&level=…` / la du elektiloj (reto) preterlasas ĝin; en kariera reĝimo uzu la liniojn *Malfacilo* / *Veturilo* de la nabo.

## Mondo, sistemoj kaj iloj

- **Vetero kaj surfacoj** — 11 veteroj (klara, pluvo, ŝtormo, nebulo, neĝo, neĝoblovo, sablotormo, hajlo, nigra glacio, varmondo, cindrofalo) kaj 6 surfacoj (asfalto, frostiĝinta lago, salskarpo, lafkampo, dunoj, marĉo) ŝanĝas tenadon, videblon kaj aspekton; lasu ilin sur Aŭto aŭ elektu ilin (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Tago kaj nokto** — tagiĝo, tago, krepusko aŭ nokto (`--time`, `?time=`), kun reflektoroj, steloj kaj grilioj.
- **Vivo apud la vojo** — pontoj, tuneloj, viaduktoj kaj montpasejoj; trafikkruciĝoj kun trajnoj; vagantaj bestoj; ramploj kaj akcelaj platoj; policanoj, kiuj postkuras troigantojn de rapido (esti kaptita signifas diskvalifikon).
- **Fuelo kaj difekto** — fuelo konsumiĝas kaj stacioj replenigas ĝin; kraŝoj difektas la karoserion kaj la motoron (malpli da maksimuma rapido, pli malrapida akcelo, pli malstreĉa stirado) kaj stacioj riparas ilin.
- **Rapidumujo, pneŭoj kaj agordo** — aŭtomata aŭ mana rapidumujo (E / Q ŝanĝas, T ŝaltas); vojaj, pluvaj, neĝaj kaj ekstervojaj pneŭoj kaj kvar agordoj (ekvilibra, sprinto, malsuprena premo, ekonomio): `--tyre`, `--setup`.
- **Rango 0–999 kaj respondeca ludado** — via rango altiĝas kun sperto kaj skalas la malfacilon (`--rank N` por superregi); estas kalkulata tag-serio, memorigo sugestas paŭzon post longa sesio kaj sciigo diras, kiam sufiĉas por hodiaŭ.
- **Insignoj kaj kolektoj** — 25 insignoj kaj kolekto de klasoj, veteroj, surfacoj, tagtempoj kaj landoj veturitaj.
- **Taga defio** — `--daily` / `?daily`: la sama etapo, veturilo kaj kondiĉoj por ĉiuj, kun mallonga rezulta kodo por kompari.
- **Fantomo** — via plej bona kuro sur etapo estas reludata kiel cejana fantomo kun tempa diferenco (konservita en `~/.turbocursa_ghost_*` aŭ `localStorage`; plej bona sur fiksita semo aŭ la taga etapo).
- **Ralio** — `--rally` / `?mode=rally`: kvin etapoj de tagiĝo ĝis nokto kun ŝanĝiĝanta vetero kaj surfaco; difekto, fuelo kaj eluzo de pneŭoj transiras; minutoj en la servoparko kalkuliĝas kontraŭ vi; la fina pozicio estas kalkulata kontraŭ 15 simulitaj skipoj.
- **Foto-reĝimo** — P libera kamerao (sagoj movas ĝin), H montras aŭ kaŝas la HUD, C konservas PNG (`turbocursa_photo_N.png`; en la retumilo ĝi elŝutiĝas).
- **Stirado** — klavaro, tuŝaj butonoj, ludregilo en la retumilo (stangoj aŭ d-pad stiras, RT/A gaso, LT/B bremso, X turbo, Start enigi, Select reen, LB/RB rapidumoj, Y mana) kaj klin-stirado en telefonoj (la butono ⟲).
- **Alirebleco** — filtriloj por kolorblindeco (`--colorblind protan|deutan|tritan|contrast`), helpoj, kiuj tenas kurbojn, recentrigas la aŭton kaj mildigas murojn (`--assist 1..3`), malrapida reĝimo (`--slow 70` = 70% de la maksimuma rapido) kaj granda interfaco (`--large`).
- **Sono** — proceda motoro kun rapidumoj, vento, pluvo, ŝtormo, hajlo, sirenoj, trajnaj kornoj, glacio, averta bipo pri fuelo, difektita motoro kaj bestaj vokoj.
- **Etapa projektilo kaj kodoj** — `--design` (reto: `?mode=design`): elektu la semon, reĝimon, veturilon, nivelon, veteron, surfacon, tempon, la kvar pejzaĝojn, kiom kurba kaj monteta estas la vojo kaj kiom longa; diagramo antaŭrigardas la vojon. Ĉiu etapo havas mallongan kodon kontrolitan kontraŭ tajperaroj `TCS1-…`: veturu ĝin per `--code CODE` aŭ `?code=CODE`; dek du zorge elektitaj etapoj kun fiksitaj aranĝoj: `--showcase` listigas ilin, `--showcase N` veturas unu; en la reta versio premu L por montri ĝin kaj kopii ligilon.
- **Urboj kaj trafikreguloj** — ĉiu etapo trairas urbojn kun bulvardoj kaj stratoj: fasadoj, trotuaroj, pasejoj, trafiklumoj (verda, flava, ruĝa), piedirantoj kaj rapideclimo. Trapaso de ruĝa lumo, troa rapido aŭ neapero de vojrajto al piedirantoj alvokas la policon (ĉe Facila monpuno kostas tempon anstataŭe); trafo de piediranto kostas tempon kaj difekton.
- **Respondeca veturado pagas** — halto ĉe ruĝa lumo, cedo de vojrajto, respekto de la limo kaj trairo de urbo sen deliktoj gajnas poentojn, tempon kaj multiplikon ĝis x3 ("GOOD DRIVER", "CLEAN CITY"); ĉiu delikto restarigas la serion. Lasi ambulancon aŭ fajrobrigadan aŭton preterpasi kun sirenoj ŝaltitaj ankaŭ pagas, bloki ĝin estas delikto.
- **Trafikŝtopoj, deturnoj kaj la RadarMap** — iuj etapoj havas trafikŝtopon: starantan vicon kun serpentuma interspaco, tra kiu vi povas ŝteliri (enveturo en ĝin estas kraŝo). Dekstra elirvojo antaŭ la ŝtopo kondukas al libera strato; la RadarMap kun direkto supren en la HUD montras la vojon antaŭe, urbojn, la ŝtopon ruĝe, la deturnon verde, la trafiklumojn kaj la tempon por trairi la ŝtopon sur la ĉefa vojo kontraŭ la elirejo.
- **Savveturiloj kaj helikopteroj** — ambulancoj kaj fajrobrigadaj aŭtoj preterpasas kun ekbrilantaj lumoj; akcidenta loko (helikoptero, kiu surteriĝas sur la vojo dum vi alproksimiĝas, ambulanco kaj fajrobrigada aŭto) blokas la dekstran lenon kaj lasas la maldekstran malfermita; trafika helikoptero ŝvebas super urboj kaj ŝtopoj.
- **Specialaj veturiloj sur la vojo kaj en la ĉielo** — 29 specoj kunhavas la trafikon: ambulanco, fajrobrigada aŭto, neĝplugilo, tirkamiono, vojlaboroj, balaa aŭto, monveturilo, lerneja buso, taksio, armea kamiono, glaciaĵa kamioneto, traktoro, rubkamiono, urba buso, fuela cisternokamiono, betonmiksilo, poŝta kamioneto, limuzino, kamplo kaj kurieraj motorcikloj, plus naŭ aviadiloj (pasaĝerŝipo, afiŝa dudeka aviadilo, varmaera balono, aerŝipo, liveranta virabelo, batalaviadiloj, paraglito, aera ambulanco, NIFO), kiuj ĵetas ombron sur la vojon kaj neniam koliziiĝas kun vi. Ĉiu havas sian propran aspekton kaj sonon.
- **Misioj, ekzercejo, parkado** — prenu pakaĵon aŭ pasaĝeron kaj liveru ĝin al la golfeto antaŭ ol la horloĝo elĉerpiĝas; la vojo havas ekzercejon (deklivo, slalomaj ringoj, ramplo) kaj parkejojn anoncitajn per pontoj kun signaloj, ĉiu pagante bonuson.
- **Malŝlosblaj servoveturiloj** — polica aŭto (10 puraj urboj), ambulanco (8 liveroj), fajrobrigada aŭto (3 tagaj defioj kaj 4 bonusoj de ekzercejo aŭ parkado), helikoptero (la aliaj tri plus 7 tagaj defioj). Ili rajtas rompi trafikregulojn, la trafiko cedas, kaj la helikoptero flugas super la trafiko kaj surteriĝas kiam malrapida.
- **Eventoj kaj aldonaĵoj** — ĉampionecoj de 7, 10 aŭ 15 etapoj kaj la ok-etapa turneo de lando (`--champ`, `--tour`, kodo `TCC1-…`); semajna defio kun rotacianta modifilo (`--weekly`); importo kaj eksporto de fantomoj (`--ghost`, `--ghost-export`); videbla aro de 8–16 rivaloj kun startkrado, inversigita krado kaj kvalifika rondo (`--pack`, `--inverted`, `--qualify`); dividita ekrano por 3–4 ludantoj kun CPU-plenigo (`--players`); vojforkoj (rapida maldekstre, pitoreska dekstre) kun la helikoptero montranta la vojon; postkurado kun la polica aŭto; ĉeno de preterpasoj valora de 200 ĝis 2000; garaĝo, kie moneroj aĉetas ĝisdatigojn (`--garage`, `--buy`); muzikaj stiloj, mph, klavaraj aranĝoj kaj sekretaj farbkodoj (`--music`, `--mph`, `--keys`, `--secret`); sirenoj por la polica aŭto, ambulanco kaj fajrobrigada aŭto. Ĉio ĉi povas esti agordita en la paĝo **EXTRAS** de la startekrano (Backspace sur la veturila ekrano). Kodkampo tie (⌨ en la retumilo) akceptas ĉampionecon, etapon, fantomon, farbvorton, DAILY aŭ WEEKLY.
- **Dek du ekspozicietapoj** — Zorge elektitaj etapoj kun fiksita aranĝo, vetero kaj tagtempo: listigu ilin per --showcase, veturu unu per --showcase N, aŭ malfermu la retan version per ?showcase=N.

## Kiel ĝi komparas, honeste

Ni komparis TURBOCURSA en novembro 2026 kun la malfermitkodaj kaj komercaj pseŭdo-3D vetkuroj, kiujn ni povis trovi. La faktoj venas el publikaj paĝoj; la verdiktoj estas niaj, kaj ĉar ni verkis la kodon, legu ilin tiel.

- Kie ĝi venkas: MIT-licenco kaj neniuj risurcoj de iu alia ludo (Cannonball bezonas la originalajn ROM-ojn kaj ĝia libretro-kerno estas nekomerca; javascript-racer estas eta lernilo), unu kodbazo por labortablo kaj retumilo, 8 lingvoj, programo de ĉirkaŭ 2,5 MB kaj ĉirkaŭ 200 aŭtomataj testoj.
- Pri reĝimoj ĝi staras ekvilibre kun la komercaj retro-vetkuroj: kariero, ĉampionecoj, landaj turneoj, tagaj kaj semajnaj defioj, ralio, dividita ekrano por 3–4 ludantoj, fantomoj, etapa projektilo kaj dek du zorge elektitaj etapoj.
- Kie ĝi malvenkas: bildo kaj arto. La baza bildo estas 640×400 pligrandigita kaj la veturiloj estas simplaj formoj, malproksime de la poluriteco de Slipstream aŭ la 4K-aspekto de Horizon Chase.
- Kie ĝi malvenkas: pruvo. Unu aŭtoro kaj unua eldono en novembro 2026, sen eksteraj provludantoj, dum la komercaj ludoj havas milojn da ludantaj recenzoj kaj jarojn da agordado.
- Kie ĝi malvenkas: etapoj kaj muziko. Plej multaj etapoj estas generitaj el semo, dum komercaj titoloj liveras dekojn da mane desegnitaj vojoj kaj komponitaj sonspuroj; la nia estas sintezita kaj neniam aŭdita per realaj laŭtparoliloj.
- Ne asociita kun iu komerca ludo aŭ marko, kaj neniu kodo, risurco aŭ varmarko estis kopiita.

La revizio por versio 1.20.0 rulis testojn kun malamikaj enigoj super ĉiu etapo kaj veturilklaso kaj trovis du realajn erarojn: vidkampo pli malgranda ol 16×10 bilderoj kraŝigis la bildigilon, kaj NaN-pozicio de sireno povis difekti la stereo-miksadon. Ambaŭ estas riparitaj kaj kovritaj de testoj.

Kontribuado: vidu CONTRIBUTING.md (regroj de "clean-room"; raportoj de provludado kaj de malnovaj Linuks-oj bonvenas). Licencoj de dependecoj: THIRD_PARTY_LICENSES.md.

## Limoj

- La WebAssembly-versio kaj la denaska son-eligo (`--features audio`, cpal) ne povis esti kompilitaj nek provitaj en la verka medio; la logiko, kiun ili envolvas, estas kovrita de testoj. La sintezita sono estis kontrolita nombre, ne aŭdite.
- La vojoj estas generitaj: malfacilo varias laŭ semo (roboto kun 70% de la pedalo finas 60 el 60 etapoj, kun 55% ankaŭ 60 el 60, sed kun nur 0,6 s en rezervo).
- Ne kopio de iu komerca ludo kaj ne asociita kun iu.
- Rapido: sur la verka maŝino denaska eldona kompilaĵo bezonas ĉirkaŭ 13 ms por bildo (99-a percentilo 23 ms), do pli malrapidaj maŝinoj povas fali sub 60 fps; la reta versio ne estis mezurita.
- Landoj: 196 estas inkluzivitaj (la 193 membroj de UN plus Vatikano, Palestino kaj Tajvano); la flagkoloroj sur la aŭtoj estas proksimumaj kaj la nomoj de landoj en la menuoj estas nur en la angla (la reta aŭto-elektilo uzas la propran tradukitan nomojn de la retumilo).
- Kariero: rivaloj estas simulitaj el la referenca tempo de la aŭtopiloto. La malfacila kurbo estis kontrolita per sintezaj ŝoforoj (kvanta ritmo gajnas la bronzan nacian pokalon, malgajnas la diamantan Mondan Pokalon), ne per realaj ludantoj, kaj la reta kariera paĝo estis testita nur kontraŭ anstataŭigita motoro.
- La malfacilaj niveloj, la 19 veturilklasoj, la obstakloj kaj la bonusoj estis ekvilibrigitaj nur per simulitaj ŝoforoj kaj aŭtomataj testoj, ne per realaj ludantoj; la kompromisoj estas kredindaj, ne agorditaj. La veturilaj spritoj estas simplaj pikseldesegnoj, kaj la standardo ĉe kontrolpunkto ankoraŭ montras "+30" ĉe ĉiu nivelo.
- La reta versio estis rulita kun la reala WebAssembly-motoro nur en senkapa Chromium ĉi tie (ne en realaj telefonoj), la denaska son-eligo neniam estis aŭdita en reala aparato, kaj la denaska subteno de ludregilo (Linukso `/dev/input/js0`) estis testita nur tra sia malkodilo, ne per fizika regilo; aliaj sistemoj ankoraŭ ne havas denaskan ludregilon.
- Ekvilibro de fuelo, polico, bestoj, difekto kaj la ralio-rivaloj estis kontrolita nur per simulitaj ŝoforoj, ne per realaj ludantoj.
- Reguloj de urboj, ŝtopoj, deturnoj kaj savveturiloj estis ekvilibrigitaj kaj testitaj nur per simulitaj ŝoforoj, ne per realaj ludantoj.
- Ekvilibro de misioj, ekzercejo kaj parkado kaj la sojloj de malŝloso estis agorditaj nur per simulitaj ŝoforoj, ne per realaj ludantoj.
- La novaj eventoj kaj aldonaĵoj estis testitaj nur per simulitaj ŝoforoj kaj aŭtomataj kontroloj: la sono (muzikaj stiloj, sirenoj) ne estis aŭskultita, nenio estis provita per fizika ludregilo aŭ telefono, la ekvilibro ne estis ludita de realaj homoj, kaj interretaj ĉampionlistoj ne estas inkluzivitaj, ĉar ili bezonas servilon.
- La dek du ekspozicietapoj malsamas intence, sed neniu krom la aŭtoro ludis ilin. La komparo kun aliaj ludoj baziĝas sur publikaj retpaĝoj legitaj en novembro 2026 kaj sur niaj propraj testoj: ni ne ludis la komercajn titolojn.

## Licenco

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafiko
640x400 programara bildigilo (sen GPU, sen dependecoj): segment-projekciita vojo, paralaksa ĉielo kun suno/luno,
steloj, nuboj kaj krestoj; atmosfera nebuleto; aldona brila lumigado (lampoj, LED-malantaŭaj lumoj, turbo-flamoj);
partikloj (polvo, ekscitoj, flamoj); postprocesa vico en `src/fx.rs`: radiusa rapideca malklarigo, bloom, kromatika
aberacio, vinjetado, ACES-tonmapado, gradigo laŭ biomo, filmgrajno.
`cargo run --release --example bench` presas la koston de bildo.

## Fraktala generado (`src/fractal.rs`)
Ĉio ĉi estas derivita el la etapa semo ĉe la starto (sen risurcoj):
- perioda valora bruo, fBm kaj krestaj multifraktaloj;
- rekursivaj branĉantaj arboj (larĝfoliaj, koniferaj frondoj kun mem-similaj branĉetoj, nudaj arboj), antaŭ-bildigitaj
  al mip-mapitaj sprite-oj; fBm-perturbitaj lumigitaj rokoj;
- Mandelbrot-rubandoj (glata koloriĝo) kiel flagoj de kontrolpunktoj;
- domajne distordita fBm-nebulozo, fBm-nuboj, fBm-aŭroraj kurtenoj, krestaj montaroj kun neĝaj kapoj;
- la vojo mem: kurboj, deklivoj kaj grundotono estas fBm-specimenoj, do ĉiu reprovo estas nova vojo.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` bildigas la unuan flagon de kontrolpunkto.

## Reĝimoj, sono, semoj
- **Versus (2 ludantoj, dividita ekrano):** `cargo run --release --features native --bin turbo -- --versus`
  P1 sagoj + Spaco (turbo), P2 WASD + maldekstra Shift. Sama etapo por ambaŭ; la unua ĉe la celo venkas. Reto: `?versus`.
- **Taga etapo:** `-- --daily` (aŭ en la reto `?daily`): sama semo por ĉiuj dum UTC-tago. `--seed N` / `?seed=N` por fiksita.
- **Sono:** tute proceda (`src/audio.rs`): motormodelo kun rapidumoj, vento, ekstervoja ronkado, turbo-siblo, efektoj de kraŝo /
  kontrolpunkto / celo, genera muziko (skalo laŭ biomo, tempo sekvas rapidon). En la retumilo ĝi komenciĝas ĉe la
  unua klavopremo aŭ tuŝo (M = silentigi). Denaska reproduktado: `--features audio` (cpal; bezonas ALSA-evoluajn dosierojn en Linukso).
  `cargo run --release --bin dump -- frames 1` ankaŭ skribas `frames/audio.wav` el la robota kuro.
- Risurcoj (fraktalaj arboj, ĉieltekstaĵoj, Mandelbrot-flagoj) estas generitaj unufoje, paralele, kaj konservitaj en kaŝmemoro por reprovoj.
