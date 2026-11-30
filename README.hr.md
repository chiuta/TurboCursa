[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Verzija: 1.20.1 · Zadnje ažuriranje: 22. studenoga 2026.

## Što je to

TURBOCURSA je pseudo-3D arkadna trkaća igra pisana u Rustu metodom „čiste sobe” (clean-room): izvorni engine, grafika, glazba i naziv, bez koda, resursa ili zaštitnih znakova iz ijedne postojeće igre. Sve što vidite i čujete generira se iz sjemena (seed): fraktalna stabla, stijene, oblaci, maglice, polarna svjetlost i transparenti kontrolnih točaka s Mandelbrotovim skupom, uz proceduralni soundtrack i zvuk motora. Jezgrena biblioteka nema nikakvih ovisnosti pri izvođenju.

Devetnaest generiranih krajolika: šuma, pustinja, sumrak, divovska svjetska stabla čije se krošnje skrivaju u oblacima, crvene slojevite mesa, plutajući otoci sa slapovima i planetom s prstenom, zrcalno jezero pod dva mjeseca, tundra s polarnom svjetlošću i snijegom koji pada, vulkan sa žilama lave, fraktalni stup dima i rekurzivne munje, sunčani ponor s koraljima i algama, kozmos s maglicom Juliina skupa i dugin put, neonska citadela Sierpińskijevih piramida i Mengerovih blokova te užareni micelijski džungl. Svaka dionica povezuje jedan klasični i tri novija krajolika redoslijedom određenim sjemenom. Još šest svjetova, mogućih i nemogućih: obrnuti svijet s drugim planinskim lancem koji visi s neba, prizmatična pustinja pod spektralnim trakama polarne svjetlosti, mehanički svijet divovskih zupčanika koji se okreću, more oblaka, crna rupa s lećom iskrivljenim akrecijskim prstenom i fraktalni kanjon prugastih slojeva.

## Uporaba

- Izvorno (native): `cargo run --release --features native --bin turbo` (dodajte `--versus` za 2 igrača, `--daily` za dnevnu dionicu, `--seed N` za fiksnu dionicu, `--lang xx` za jezik).
- Web: `./build_web.sh` stvara jednu izvanmrežnu datoteku `dist/turbocursa.html` (dodirne kontrole, odabir jezika, osobni rekord). Parametri: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Kontrole: strelice ili WASD, Razmaknica = turbo, Enter = ponovni pokušaj, M = isključi zvuk. Igrač 2: WASD + lijevi Shift.
- Sučelje i dokumentacija: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. Tekst u igri koristi pikselni font; naglasci se crtaju kao oznaka iznad slova.
- Načini: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (utrka s računalnim suparnikom), `--versus` (2 igrača); web: `?mode=NAME`. Karijera: `--career` (divizije, lige i kupovi, sprema se)
- Demo: `--demo` prepušta umjetnoj inteligenciji vožnju u svakom načinu na svakoj težini, dionicu za dionicom (demo automobil je zaštićen i ne troši gorivo; ništa se ne sprema)
- Pauza: `Esc` pauzira dionicu u tijeku (Esc nastavlja, Enter ponovno pokreće); igra se pauzira i kad prozor izgubi fokus. `--calm` (ili postavka smanjenog kretanja sustava u pregledniku) uklanja potresanje zaslona i ublažava bljeskove; `--help` i `--version` navode opcije.

## Načini igre

- **Kampanja** — Pobijedite sat kroz četiri generirana krajolika; kontrolne točke dodaju vrijeme.
- **Vremenska vožnja** — Bez prometa, sat broji uvis: završite što brže možete.
- **Beskonačno** — Krugovi bez kraja: svaki krug je posve nova generirana dionica, +25 s za svaki.
- **Špica** — Trostruki promet; svako pretjecanje donosi 0,8 sekundi.
- **Lov na kugle** — Slijedite tekuće fraktalne tragove kugli; svaka dodaje vrijeme i kombinaciju.
- **Slalom kroz prstenove** — Provucite se kroz prstenove: svaki prolaz povećava množitelj kombinacije, promašaj košta sekundu.
- **Preokret** — Upravljanje se okreće u zrcalnu sliku šest sekundi od svakih četrnaest.
- **Zamračenje** — Tama: vidljiv je samo stožac farova, krajolik je tek glasina.
- **Zen** — Bez sata, bez prometa, bez sudara: samo vozite kroz beskonačne krajolike.
- **Protiv CPU-a** — Utrkujte se s računalnim suparnikom na istoj dionici, podijeljeni zaslon.
- **2 igrača** — Dva čovjeka, jedna dionica, podijeljeni zaslon: pobjeđuje tko prvi stigne do cilja.

## Karijera

Pokrenite s `--career` (web: `?mode=career`). Napredak se sprema automatski (datoteka `~/.turbocursa_career` u izvornoj inačici, `localStorage` u pregledniku).
- **Divizije** — Bronca, Srebro, Zlato, Platina, Dijamant. Svaka sezona je liga od šest kola s 12 vozača: prva trojica prelaze u višu, posljednja trojica u nižu; dijamantni prvak dobiva wild card za Svjetski kup.
- **Kupovi s eliminacijskim rundama** — Vaše vrijeme kruga uspoređuje se sa simuliranim suparnicima čija snaga raste s kupom i divizijom; najsporiji ispadaju u svakoj rundi (16 → 8 → 4 → finale u nacionalnom kupu; do 32 → 24 → 16 → 8 → 4 → finale u Svjetskom kupu).
- **Višestruke kvalifikacije** — Dvije prilike za *repasaž* (repechage) po kupu: ako ispadnete, najbolji među ispalima voze ponovno, a prva dvojica se vraćaju.
- **Ljestvica** — Dođite do finala svog **nacionalnog kupa** da biste se kvalificirali za **kontinentalni kup**; dođite do njegova finala za **interkontinentalni kup**; dođite do tog finala za **Svjetski kup**.
- **Svaka zemlja** — 196 zemalja na šest kontinenata; možete se prijaviti i na nacionalni kup bilo koje druge zemlje (gostujući kupovi) i za svaki osvojiti pehar u vitrini s trofejima.
- **Ljestvice poretka** — svjetska ljestvica od 300 vozača plus vi, ljestvica nacija, tablica lige i vaša statistika.

## Automobili zemalja

Svaka zemlja ima svoj trkaći automobil: livreju obojenu njezinim nacionalnim bojama (približno, izvorna grafika) s registarskom pločicom i profil upravljivosti (najveća brzina, ubrzanje, prianjanje, 2–4 turbo punjenja). Profil je proračun nulte sume, pa nijedna zemlja nema strogo bolji automobil. Odaberite ga s `--car RO` (ili `--car random`), `?car=RO` na webu, ili pregledajte sve u garaži karijere; u karijeri se automatski koristi automobil vaše zemlje.

## Težina, vozila, prepreke i bonusi

- **5 razina težine** — Lako, Normalno, Teško, Stručno, Ludo: one skaliraju početni sat i bonuse kontrolnih točaka (×2,0 … ×1,6), količinu i brzinu prometa, koliko prepreka i bonusa leži na cesti te koliko brzine košta sudar. U načinu karijere razina čini i simulirane suparnike jačima ili slabijima.
- **19 klasa vozila** za vaš automobil: sportski automobil, limuzina, gradski mikroautomobil, kamion, poluprikolica (TIR), moped, motocikl, trocikl, tuk-tuk, kvad, buggy, bolid formule, reli automobil, pick-up, kombi, autobus, traktor, limuzina za svečane prilike i monster truck. Svaka zadržava livreju i profil upravljivosti zemlje te dodaje vlastiti kompromis: najveća brzina, ubrzanje, prianjanje, širina, otpornost na sudar i sat. Dvokotači su uski, okretni i krhki; autobusi, traktori i monster truckovi su široki i žilavi; bolid formule je najbrži i najkrhkiji.
- **Mješoviti promet**: automobili, mikroautomobili, kamioni, poluprikolice, autobusi, traktori, motocikli i trocikli; što je razina viša, to je više teških vozila.
- **Na cesti**: prepreke (čunjevi, mrlje ulja, barijere, rupe, lokve, blato) i bonusi (+4 s, dodatno turbo punjenje, ubrzanje, štit, novčići, zamrzavanje prometa, ×2 bodovi). Aktivni učinci prikazuju se kao obojene trake ispod sata.
- **Zaslon odabira** na početku svake igre: ← → vozilo, ↑ ↓ težina, Enter za početak, Backspace za povratak na njega. `--class` / `--level` / `--nopick` (izvorna inačica) ili `?class=…&level=…` / dva birača (web) preskaču ga; u načinu karijere koristite retke *Težina* / *Vozilo* u središnjem izborniku.

## Svijet, sustavi i alati

- **Vrijeme i podloge** — 11 vremenskih prilika (vedro, kiša, oluja, magla, snijeg, mećava, pješčana oluja, tuča, poledica, toplinski val, pad pepela) i 6 podloga (asfalt, zaleđeno jezero, solna ravnica, polje lave, dine, močvara) mijenjaju prianjanje, vidljivost i izgled; ostavite ih na Auto ili ih odaberite (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Dan i noć** — zora, dan, sumrak ili noć (`--time`, `?time=`), s farovima, zvijezdama i zrikavcima.
- **Život uz cestu** — mostovi, tuneli, vijadukti i planinski prijevoji; željezničko-cestovni prijelazi s vlakovima; životinje koje lutaju; rampe i ubrzivači; policija koja progoni prebrze vozače (uhvaćeni znači diskvalifikacija).
- **Gorivo i oštećenja** — gorivo se troši, a postaje ga nadopunjuju; sudari oštećuju karoseriju i motor (manja najveća brzina, sporije ubrzanje, labavije upravljanje), a postaje ih popravljaju.
- **Mjenjač, gume i podešavanje** — automatski ili ručni mjenjač (E / Q mijenja brzine, T prebacuje); cestovne, kišne, snježne i terenske gume te četiri podešavanja (uravnoteženo, sprint, potisak prema dolje, ekonomično): `--tyre`, `--setup`.
- **Rang 0–999 i odgovorna igra** — vaš rang raste s iskustvom i skalira težinu (`--rank N` za nadjačavanje); broji se niz dana, podsjetnik predlaže stanku nakon duge sesije, a obavijest kaže kada je za danas dovoljno.
- **Značke i zbirke** — 25 znački i zbirka vožnjom isprobanih klasa, vremenskih prilika, podloga, doba dana i zemalja.
- **Dnevni izazov** — `--daily` / `?daily`: ista dionica, vozilo i uvjeti za sve, s kratkim kodom rezultata za usporedbu.
- **Duh** — vaša najbolja vožnja na dionici reproducira se kao cijan duh s vremenskom razlikom (sprema se u `~/.turbocursa_ghost_*` ili `localStorage`; najbolja na fiksnom sjemenu ili dnevnoj dionici).
- **Reli** — `--rally` / `?mode=rally`: pet dionica od zore do noći s promjenjivim vremenom i podlogom; oštećenja, gorivo i istrošenost guma prenose se; minute u servisnom parku idu vama na štetu; konačni plasman računa se prema 15 simuliranih posada.
- **Foto način** — P slobodna kamera (strelice je pomiču), H prikazuje ili skriva HUD, C sprema PNG (`turbocursa_photo_N.png`; u pregledniku se preuzima).
- **Kontrole** — tipkovnica, dodirne tipke, gamepad u pregledniku (palice ili d-pad upravljaju, RT/A gas, LT/B kočnica, X turbo, Start enter, Select natrag, LB/RB brzine, Y ručni) i upravljanje naginjanjem na telefonima (tipka ⟲).
- **Pristupačnost** — filtri za daltonizam (`--colorblind protan|deutan|tritan|contrast`), pomoćne funkcije koje drže zavoje, centriraju automobil i ublažavaju zidove (`--assist 1..3`), spori način (`--slow 70` = 70 % najveće brzine) i veliko sučelje (`--large`).
- **Zvuk** — proceduralni motor s brzinama, vjetar, kiša, oluja, tuča, sirene, trube vlakova, led, zvučni signal upozorenja na gorivo, oštećeni motor i glasanje životinja.
- **Dizajner dionica i kodovi** — `--design` (web: `?mode=design`): odaberite sjeme, način, vozilo, razinu, vrijeme, podlogu, doba dana, četiri krajolika, koliko je cesta vijugava i brdovita te koliko je duga; grafikon prikazuje pregled ceste. Svaka dionica ima kratak kod `TCS1-…` zaštićen od tipfelera: vozite je s `--code CODE` ili `?code=CODE`; dvanaest odabranih dionica s fiksnim rasporedom: `--showcase` ih navodi, `--showcase N` vozi jednu; u web inačici pritisnite L da je prikažete i kopirate poveznicu.
- **Gradovi i prometna pravila** — svaka dionica prolazi kroz gradove s bulevarima i ulicama: pročelja, nogostupi, pješački prijelazi, semafori (zeleno, žuto, crveno), pješaci i ograničenje brzine. Prolazak kroz crveno, prebrza vožnja ili nepropuštanje pješaka zove policiju (na Lako umjesto toga kazna košta vrijeme); udar u pješaka košta vrijeme i štetu.
- **Odgovorna vožnja se isplati** — zaustavljanje na crveno, propuštanje, poštovanje ograničenja i prolazak kroz grad bez prekršaja donose bodove, vrijeme i množitelj do x3 („GOOD DRIVER”, „CLEAN CITY”); svaki prekršaj prekida niz. Propuštanje hitne pomoći ili vatrogasnog vozila s uključenom sirenom također se isplati, a blokiranje je prekršaj.
- **Gužve, obilaznice i RadarMap** — neke dionice imaju prometnu gužvu: stajaći red s vijugavim prolazom kroz koji možete provući vozilo (ulazak u nju je sudar). Odvojak udesno prije gužve vodi na slobodnu ulicu; RadarMap u HUD-u, okrenut u smjeru vožnje, prikazuje cestu ispred, gradove, gužvu crveno, obilaznicu zeleno, semafore te vrijeme prolaska kroz gužvu na glavnoj cesti naspram izlaza.
- **Hitna vozila i helikopteri** — hitne pomoći i vatrogasna vozila pretječu s treperavim svjetlima; mjesto nesreće (helikopter koji slijeće na cestu dok se približavate, hitna pomoć i vatrogasno vozilo) blokira desnu traku, a lijevu ostavlja slobodnom; prometni helikopter lebdi iznad gradova i gužvi.
- **Posebna vozila na cesti i na nebu** — 29 vrsta dijeli promet: hitna pomoć, vatrogasno vozilo, snježni plug, vučna služba, radovi na cesti, čistilica, vozilo za prijevoz novca, školski autobus, taksi, vojni kamion, kombi za sladoled, traktor, smećar, gradski autobus, cisterna za gorivo, miješalica za beton, poštanski kombi, limuzina, kamper i kurirski motocikl, plus devet zrakoplova (putnički zrakoplov, dvokrilac s transparentom, balon na vrući zrak, zračni brod, dostavni dron, lovci, jedriličarski padobran, zračna hitna pomoć, NLO) koji bacaju sjenu na cestu i nikad se ne sudaraju s vama. Svako ima svoj izgled i zvuk.
- **Misije, poligon, parkiranje** — pokupite paket ili putnika i dostavite ga na odredište prije isteka sata; ruta ima poligon (nagib, slalomski prstenovi, rampa) i parkirališta najavljena portalima, od kojih svako donosi bonus.
- **Otključiva službena vozila** — policijski automobil (10 čistih gradova), hitna pomoć (8 dostava), vatrogasno vozilo (3 dnevna izazova i 4 bonusa s poligona ili parkiranja), helikopter (ostala tri plus 7 dnevnih izazova). Smiju kršiti prometna pravila, promet im ustupa prednost, a helikopter leti iznad prometa i slijeće kad je spor.
- **Događaji i dodaci** — prvenstva od 7, 10 ili 15 dionica i osmodionična tura zemlje (`--champ`, `--tour`, kod `TCC1-…`); tjedni izazov s promjenjivim modifikatorom (`--weekly`); uvoz i izvoz duhova (`--ghost`, `--ghost-export`); vidljiva skupina od 8–16 suparnika sa startnom rešetkom, obrnutom rešetkom i kvalifikacijskim krugom (`--pack`, `--inverted`, `--qualify`); podijeljeni zaslon za 3–4 igrača s popunom CPU-om (`--players`); račvanja rute (brza lijevo, slikovita desno) s helikopterom koji pokazuje put; potjera s policijskim automobilom; lanac pretjecanja vrijedan od 200 do 2000; garaža u kojoj novčići kupuju nadogradnje (`--garage`, `--buy`); glazbeni stilovi, mph, rasporedi tipki i tajni kodovi boja (`--music`, `--mph`, `--keys`, `--secret`); sirene za policijski automobil, hitnu pomoć i vatrogasno vozilo. Sve se to može postaviti na stranici **EXTRAS** početnog zaslona (Backspace na zaslonu vozila). Polje za kod tamo (⌨ u pregledniku) prima prvenstvo, dionicu, duha, riječ za boju, DAILY ili WEEKLY.
- **Dvanaest izložbenih dionica** — Odabrane dionice s fiksnim rasporedom, vremenom i dobom dana: navedite ih s --showcase, vozite jednu s --showcase N ili otvorite web inačicu s ?showcase=N.

## Kako se uspoređuje, iskreno

TURBOCURSA smo u studenome 2026. usporedili s pseudo-3D trkaćim igrama otvorenog koda i komercijalnima koje smo mogli pronaći. Činjenice potječu s javnih stranica; ocjene su naše, a kako smo mi napisali kod, čitajte ih s tim na umu.

- Gdje pobjeđuje: licenca MIT i nikakvi resursi iz neke druge igre (Cannonball treba izvorne ROM-ove, a njegova libretro jezgra nije komercijalna; javascript-racer je mali vodič), jedna kodna baza za radnu površinu i preglednik, 8 jezika, binarna datoteka od oko 2,5 MB i oko 200 automatiziranih testova.
- U načinima igre izjednačena je s komercijalnim retro trkaćim igrama: karijera, prvenstva, ture zemalja, dnevni i tjedni izazovi, reli, podijeljeni zaslon za 3–4 igrača, duhovi, dizajner dionica i dvanaest odabranih dionica.
- Gdje gubi: slika i grafika. Osnovna slika je 640×400 povećana, a vozila su jednostavni oblici, daleko od dorađenosti Slipstreama ili 4K izgleda Horizon Chasea.
- Gdje gubi: dokaz. Jedan autor i prvo izdanje u studenome 2026., bez vanjskih testera igranja, dok komercijalne igre imaju tisuće recenzija igrača i godine ugađanja.
- Gdje gubi: dionice i glazba. Većina dionica generira se iz sjemena, dok komercijalni naslovi isporučuju desetke ručno dizajniranih staza i skladane soundtrackove; naš je sintetiziran i nikad nije slušan na pravim zvučnicima.
- Nije povezana ni s jednom komercijalnom igrom ni markom, a nikakav kod, resursi ni zaštitni znakovi nisu kopirani.

Revizija za verziju 1.20.0 provela je testove neprijateljskog unosa nad svakom dionicom i klasom vozila te pronašla dvije stvarne greške: prikaz manji od 16×10 piksela rušio je renderer, a NaN položaj sirene mogao je pokvariti stereo miks. Obje su ispravljene i pokrivene testovima.

Doprinos: vidi CONTRIBUTING.md (pravila clean-rooma; dobrodošla izvješća o testiranju igre i o starom Linuxu). Licence ovisnosti: THIRD_PARTY_LICENSES.md.

## Ograničenja

- WebAssembly inačica i izvorni zvučni izlaz (`--features audio`, cpal) nisu se mogli izgraditi ni testirati u autorovu okruženju; logika koju omataju pokrivena je testovima. Sintetizirani zvuk provjeren je numerički, a ne sluhom.
- Staze su generirane: težina varira ovisno o sjemenu (bot s 70 % gasa završava 60 od 60 dionica, s 55 % također 60 od 60, ali samo s 0,6 s rezerve).
- Nije kopija nijedne komercijalne igre i nije povezana ni s jednom.
- Brzina: na autorovu računalu izvorna release inačica treba oko 13 ms po okviru (99. percentil 23 ms), pa sporija računala mogu pasti ispod 60 fps; inačica za preglednik nije mjerena.
- Zemlje: uključeno ih je 196 (193 članice UN-a plus Vatikan, Palestina i Tajvan); boje zastava na automobilima su približne, a nazivi zemalja u izbornicima samo su na engleskom (web birač automobila koristi prevedene nazive samog preglednika).
- Karijera: suparnici se simuliraju prema referentnom vremenu autopilota. Krivulja težine provjerena je sintetičkim vozačima (tempo na razini pare osvaja brončani nacionalni kup, gubi dijamantni Svjetski kup), a ne pravim igračima, a web stranica karijere testirana je samo s lažnim (stubbed) engineom.
- Razine težine, 19 klasa vozila, prepreke i bonusi uravnoteženi su samo sa simuliranim vozačima i automatiziranim testovima, a ne s pravim igračima; kompromisi su uvjerljivi, ali ne i ugođeni. Sprajtovi vozila jednostavni su pikselni crteži, a transparent kontrolne točke i dalje na svakoj razini piše „+30”.
- Web inačica pokrenuta je sa stvarnim WebAssembly engineom samo u headless Chromiumu ovdje (ne na pravim telefonima), izvorni zvučni izlaz nikad nije slušan na pravom uređaju, a izvorna podrška za gamepad (Linux `/dev/input/js0`) testirana je samo preko njezina dekodera, a ne s fizičkim gamepadom; ostali sustavi još nemaju izvornu podršku za gamepad.
- Ravnoteža goriva, policije, životinja, oštećenja i reli suparnika provjerena je samo sa simuliranim vozačima, a ne s pravim igračima.
- Pravila gradova, gužvi, obilaznica i hitnih vozila uravnotežena su i testirana samo sa simuliranim vozačima, a ne s pravim igračima.
- Ravnoteža misija, poligona i parkiranja te pragovi otključavanja ugođeni su samo sa simuliranim vozačima, a ne s pravim igračima.
- Novi događaji i dodaci testirani su samo sa simuliranim vozačima i automatiziranim provjerama: zvuk (glazbeni stilovi, sirene) nije slušan, ništa nije isprobano na fizičkom gamepadu ni telefonu, ravnotežu nisu igrali pravi ljudi, a mrežne ljestvice nisu uključene jer trebaju poslužitelj.
- Dvanaest izložbenih dionica namjerno se razlikuju, ali ih nitko osim autora nije igrao. Usporedba s drugim igrama temelji se na javnim web stranicama čitanima u studenome 2026. i na našim testovima: komercijalne naslove nismo igrali.

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafika
Softverski renderer 640x400 (bez GPU-a, bez ovisnosti): cesta projicirana po segmentima, paralaksno nebo sa suncem/mjesecom,
zvijezde, oblaci i grebeni; atmosferska izmaglica; aditivno sjajno osvjetljenje (svjetiljke, LED stražnja svjetla, turbo plamenovi);
čestice (prašina, iskre, plamenovi); post pipeline u `src/fx.rs`: radijalno zamućenje brzine, bloom, kromatska
aberacija, vinjetiranje, ACES tonemapping, gradacija po biomu, zrnatost filma.
`cargo run --release --example bench` ispisuje cijenu okvira.

## Fraktalno generiranje (`src/fractal.rs`)
Sve se izvodi iz sjemena dionice pri pokretanju (bez resursa):
- periodični value noise, fBm i grebenasti multifraktali;
- rekurzivna razgranata stabla (listopadna, crnogorična s granama i samosličnim grančicama, gola stabla), unaprijed renderirana
  u mip-mapirane sprajtove; osvijetljene stijene poremećene fBm-om;
- Mandelbrotove vrpce (glatko bojenje) kao transparenti kontrolnih točaka;
- maglica s domain-warped fBm-om, fBm oblaci, fBm zavjese polarne svjetlosti, grebenasti planinski lanci sa snježnim vrhovima;
- sama cesta: zavoji, brda i ton tla su fBm uzorci, pa je svaki ponovni pokušaj nova staza.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` renderira prvi transparent kontrolne točke.

## Načini, zvuk, sjemena
- **Versus (2 igrača, podijeljeni zaslon):** `cargo run --release --features native --bin turbo -- --versus`
  P1 strelice + Razmaknica (turbo), P2 WASD + lijevi Shift. Ista dionica za oba; pobjeđuje tko prvi stigne do cilja. Web: `?versus`.
- **Dnevna dionica:** `-- --daily` (ili web `?daily`): isto sjeme za sve tijekom UTC dana. `--seed N` / `?seed=N` za fiksno.
- **Zvuk:** posve proceduralan (`src/audio.rs`): model motora s brzinama, vjetar, tutnjava izvan ceste, turbo šuštanje, efekti sudara /
  kontrolne točke / cilja, generativna glazba (ljestvica po biomu, tempo prati brzinu). U pregledniku počinje
  prvim pritiskom tipke ili dodirom (M = isključi zvuk). Izvorna reprodukcija: `--features audio` (cpal; na Linuxu treba ALSA dev datoteke).
  `cargo run --release --bin dump -- frames 1` također zapisuje `frames/audio.wav` iz vožnje bota.
- Resursi (fraktalna stabla, teksture neba, Mandelbrotovi transparenti) generiraju se jednom, paralelno, i pohranjuju u predmemoriju za ponovne pokušaje.
