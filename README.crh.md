[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Nusha: 1.20.1 · Soñki yañartma: 2026 senesi 22 noyabr

## Bu nedir

TURBOCURSA — Rust tilinde yazılğan, sıfırdan (clean-room) yaratılğan psevdo-3B (pseudo-3D) arcade yarış oyunıdır: asıl motor, tasvir, musiqi ve ad; mevcut ögbir oyundan kod, resurs yaki ticaret markası alınmadı. Körgen ve eşitken er şey bir tohumdan (seed) yaratıla: fraktal ağaçlar, qayalar, bulutlar, bulutsılar, şimal parıltıları ve Mandelbrot kontrol noqtası bayraqları; ayrıca prosedural bir musiqi ve motor sesi. Esas kütüphanenin çalışma vaqtı bağlılığı yoq.

On doquz yaratılğan manzara: orman, çöl, aqşam qararğanı, tepeleri bulutlar içinde yoq olğan kolossal dünya ağaçları, qırmızı qatlamlı mesalar, şelalelerli yüzgen adalar ve halqalı bir sayyare, eki ayğa malik ayna köl, qar yağğan şimal parıltılı tundra, lava damarlı bir yanar dağ, fraktal bir tütün sütunı ve rekursiv şimşek, mercanlı ve deñiz otlı kuneşli bir uçurum, Julia kümesi bulutsılı ve gökquşağı yollı bir kosmos, Sierpinski piramidalarından ve Menger blokların neon qalesi ve parlağan mantar miselli bir cungli. Er merhale tohumğa bağlı bir tertipte bir klassik ve üç yañı manzaranı birbirine bağlay. Daa altı dünya, mümkün ve mümkün olmağan: köktan asılğan ikinci bir dağ silsilesi olğan çevirilgen dünya, spektr renkli şimal parıltısı bantları altında prizma çölü, aylanğan devasa dişlilerden ibaret saat mexanizması dünyası, bir bulut deñizi, linzalanğan toplanma halqalı qara deşik ve bantlı qatlamlardan ibaret fraktal bir kanyon.

## Qullanuv

- Yerli: `cargo run --release --features native --bin turbo` (2 oyuncı içün `--versus`, kunlük merhale içün `--daily`, sabit merhale içün `--seed N`, til içün `--lang xx` ilâve etiñiz).
- Web: `./build_web.sh` internetsiz bir dosya olğan `dist/turbocursa.html` dosyasını yarata (tokunuv idaresi, til saylayıcısı, şahsiy rekord). Parametrler: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- İdare: oqlar yaki WASD, Boşluq = turbo, Enter = tekrar sına, M = sesni qapat. 2-nci oyuncı: WASD + Sol Shift.
- Interfeys ve belgeler: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. Oyun içindeki metinde piksel şrift qullanıla; aksentler arifniñ üstünde bir işaret olaraq çizile.
- Rejimler: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (kompyuter raqibi ile yarış), `--versus` (2 oyuncı); web: `?mode=NAME`. Karyera: `--career` (divizionlar, liglar ve kuboklar; saqlana)
- Demo: `--demo` bir yapay zeka pilotınıñ er rejimde, er qıyınlıqta, merhale-merhale sürmesini temin ete (demo arabası qorunğan ve yaqıt sarf etmey; ögbir şey saqlanmay)
- Pauza: `Esc` işleyatqan merhaleni toqtata (Esc devam ettire, Enter yañıdan başlata); pencere odaqnı yoğaltqanda oyun da toqtay. `--calm` (yaki brauzerde sistemanıñ azaltılğan areket sazlaması) ekran sarsıntısını çetleştire ve parlamaları yumuşata; `--help` ve `--version` variantlarnı kösterir.

## Oyun rejimleri

- **Kampaniya** — Dört yaratılğan manzara boyunca vaqıtqa qarşı yarışıñız; kontrol noqtaları vaqıt ilâve ete.
- **Vaqıtqa qarşı** — Trafik yoq, saat ilerige sayay: mümkün olğanı qadar tez bitiriñiz.
- **Nihayetsiz** — Daima aylanalar: er aylana yañı yaratılğan merhaledir, er biri +25 san.
- **Zirve saat** — Üç kerre trafik; er ozıp keçüv size 0,8 saniye qazandıra.
- **Küre avı** — Aqqan fraktal küre izlerini ardınca barıñız; er küre vaqıt ve kombo ilâve ete.
- **Halqa slalomı** — Halqalardan keçiñiz: er keçiş kombo çarpanını arttıra, qaçırılğan halqa bir saniye alıp kete.
- **Tersine çevirüv** — Er on dört saniyeniñ altısında idare ayna tasviri kibi çevirile.
- **Qararuv** — Qarañğılıq: yalñız far konusı körüne, manzara bir şayiadan ibaret.
- **Zen** — Saat yoq, trafik yoq, qaza yoq: yalñız nihayetsiz manzaralar boyunca sürüñiz.
- **CPU'ğa qarşı** — Bir merhalede, bölünğen ekranda kompyuter idare etken raqiple yarışıñız.
- **2 oyuncı** — Eki adam, bir merhale, bölünğen ekran: bitişke birinci yetken yeñe.

## Karyera

`--career` ile çalıştırıñız (web: `?mode=career`). İlerleyiş avtomatik saqlana (yerli olaraq `~/.turbocursa_career` dosyasına, brauzerde `localStorage` içine).
- **Divizionlar** — Bronza, Kümüş, Altın, Platina, Elmas. Er sezon 12 sürücili altı oyunlıq ligadır: ilk üçü yüksele, soñki üçü tüşe; Elmas şampionı Dünya Kubogı içün wild card qazana.
- **Eleme turlu kuboklar** — Aylana vaqtıñız küçü kubokqa ve divizionğa köre artqan simulyasiya etilgen raqiplerniñ vaqtı ile qıyaslana; er turda eñ yavaşlar çıqarıla (milliy kubokta 16 → 8 → 4 → final; Dünya Kubogında 32'ge qadar 32 → 24 → 16 → 8 → 4 → final).
- **Çoq saylanuv** — Er kubokta eki *repechage* (ikinci fırsat): çıqarılsañız, çıqarılğanlarnıñ eñ yahşıları tekrar yarışa ve ilk ekisi qayta.
- **Merdiven** — **Qıt'a kubogıñızğa** qatnaşmaq içün **milliy kubogıñıznıñ** finaline yetişiñiz; **qıt'alararası kuboq** içün onıñ finaline; **Dünya Kubogı** içün o finalge yetişiñiz.
- **Er memleket** — Altı qıt'ada 196 memleket; ayrıca ğayrı er memleketniñ milliy kubogına da qatnaşa bilesiñiz (misafir kuboklar) ve er biri içün kubok şkafına bir kubok ilâve ete bilesiñiz.
- **Sıralamalar** — 300 sürücü ve siz ile dünya sıralaması, memleketler sıralaması, liga cedveli ve istatistikañız.

## Memleket arabaları

Er memleketniñ öz yarış arabası bar: milliy renklerinden boyalğan kaplama (yaqınlaştırılğan, asıl tasvir), nomer levhası ve idare profili (azamiy sürat, tezlenüv, yol tutuv, 2-4 turbo zaryadı). Profil sıfır-yığındılı bir bütçedir, şuña köre ögbir memleketniñ qatiy yahşı arabası yoq. Onı `--car RO` (yaki `--car random`) ile, webde `?car=RO` ile saylañız yaki karyera Garajında er birine baqıñız; karyerada öz memleketiñizniñ arabası avtomatik qullanıla.

## Qıyınlıq, vasıtalar, manialar ve bonuslar

- **5 qıyınlıq seviyesi** — Oñay, Adiy, Qıyın, Mütehassıs, Deli: olar başlanğıç saatni ve kontrol noqtası bonuslarını (×2,0 … ×1,6), trafikniñ miqdarını ve süratini, yolda neçe mania ve bonus bulunğanını ve qazanıñ ne qadar sürat alıp ketkenini ölçeklendire. Karyera rejiminde seviye ayrıca simulyasiya etilgen raqiplerni küçlü yaki zayıf ete.
- Arabañız içün **19 vasıta sınıfı**: sport araba, sedan, şeer mikroarabası, yük arabası, yarım qatnaşlı TIR, moped, motosiklet, trayk, tuk-tuk, kvadrotsikl, baggi, formula arabası, ralli arabası, pikap, mikroavtobus, avtobus, traktor, limuzin ve canavar yük arabası. Er biri memleketniñ kaplamasını ve idare profilini saqlay ve öz müvazenesini ilâve ete: azamiy sürat, tezlenüv, yol tutuv, kenişlik, çarpışuvğa davamlılıq ve saat. İki tekerlekliler dar, çevik ve nazikdir; avtobuslar, traktorlar ve canavar yük arabaları keniş ve berkdir; formula arabası eñ tez ve eñ nazik olğandır.
- **Qarışıq trafik**: arabalar, mikroarabalar, yük arabaları, yarım qatnaşlı TIRlar, avtobuslar, traktorlar, motosikletler ve traykler; seviye yüksek olğan sayın, ağır vasıtalar çoqlaşa.
- **Yolda**: manialar (konuslar, yağ lekeleri, bariyerler, çuqurlar, suv birikintileri, çamur) ve bonuslar (+4 san, ilâve turbo zaryadı, sürat artımı, qalqan, tañgalar, trafikni donduruv, ×2 hesap). Faal tesirler saat altında renkli çubuqlar olaraq kösterile.
- Er oyunnıñ başında **saylav ekranı**: ← → vasıta, ↑ ↓ qıyınlıq, başlamaq içün Enter, oña qaytmaq içün Backspace. `--class` / `--level` / `--nopick` (yerli) yaki `?class=…&level=…` / eki saylayıcı (web) onı atlata; karyera rejiminde merkeziñ *Qıyınlıq* / *Vasıta* satırlarını qullanıñız.

## Dünya, sistemler ve vasıtalar

- **Ava ve yüzler** — 11 ava (açıq, yağmur, fırtına, tüman, qar, boran, qum fırtınası, dolu, qara buz, qızğın ava, kül yağışı) ve 6 yüz (asfalt, donğan köl, tuz tüzlük, lava tarlası, qum tepeleri, bataqlıq) yol tutuvını, körünüvni ve tasvirni deñiştire; Avtomatik'te qaldırıñız yaki özüñiz saylañız (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Kündüz ve gece** — tañ, kündüz, aqşam qararğanı yaki gece (`--time`, `?time=`); farlar, yıldızlar ve cırcır böceklerile.
- **Yol boyunda ömür** — köprüler, tunnellar, viaduklar ve dağ aşuvları; trenli temir yol keçitleri; gezgen ayvanlar; rampalar ve tezleştirüv taxtaları; süratni aşırğanlarnı quvğan polis (tutulmaq — diskvalifikatsiya demek).
- **Yaqıt ve zarar** — yaqıt azala, istasyonlar onı toldura; qazalar kuzovğa ve motorğa zarar bere (daa az azamiy sürat, daa yavaş tezlenüv, gevşek idare) ve istasyonlar olarnı tüzete.
- **Vites qutusı, tekerler ve sazlama** — avtomatik yaki qol ile vites qutusı (E / Q ile vites deñiştirile, T almaştıra); yol, yağmur, qar ve yolsız tekerler ve dört sazlama (müvazeneli, sprint, aşağı basım, iqtisad): `--tyre`, `--setup`.
- **0–999 daracası ve mesul oyun** — daracañız tecribe ile yükşele ve qıyınlıqnı ölçeklendire (özgertmek içün `--rank N`); kün seriyası sayıla, uzun seansdan soñ bir ihtar fasıla teklif ete ve bir bildiriv bugünlik yeter olğanını ayta.
- **Nişanlar ve kollektsiyalar** — 25 nişan ve sürülgen sınıflarnıñ, avalarnıñ, yüzlerniñ, kün vaqıtlarınıñ ve memleketlerniñ kollektsiyası.
- **Kunlük meydan oquv** — `--daily` / `?daily`: er kes içün bir merhale, vasıta ve şartlar; qıyaslamaq içün qısqa netice kodu.
- **Ruh** — bir merhaledeki eñ yahşı yarışıñız, vaqıt farqı ile feyruze renkli ruh olaraq tekrar oynala (`~/.turbocursa_ghost_*` yaki `localStorage` içine saqlana; sabit tohumda yaki kunlük merhalede eñ yahşısı).
- **Ralli** — `--rally` / `?mode=rally`: tañdan geceğe qadar, deñişken ava ve yüzlü beş merhale; zarar, yaqıt ve tekerler aşınuvı keçe; servis parkı daqiqaları aleyhiñizge sayıla; soñki yer 15 simulyasiya etilgen ekipaja qarşı esaplana.
- **Fotoğraf rejimi** — P serbest kamera (oqlar onı oynata), H HUD'nı köstere yaki gizley, C bir PNG saqlay (`turbocursa_photo_N.png`; brauzerde yüklene).
- **İdare** — klaviatura, tokunuv tuğmeleri, brauzerde oyun pulti (çubuqlar yaki yön tuğmeleri idare ete, RT/A gaz, LT/B tormoz, X turbo, Start kirüv, Select keri, LB/RB vitesler, Y qol ile) ve telefonlarda eğilüv ile idare (⟲ tuğması).
- **Erişilebilirlik** — renk körlügi süzgeçleri (`--colorblind protan|deutan|tritan|contrast`), bükülmelerni tutqan, arabanı qaytadan ortalağan ve divarlarnı yumuşatqan yardımcılar (`--assist 1..3`), yavaş rejim (`--slow 70` = azamiy süratniñ %70'i) ve büyük interfeys (`--large`).
- **Ses** — vitesli prosedural motor, rüzgâr, yağmur, fırtına, dolu, sirenalar, tren sirenaları, buz, yaqıt ihtar bipi, zarar körgen motor ve ayvan sesleri.
- **Merhale tasarımcısı ve kodlar** — `--design` (web: `?mode=design`): tohumnı, rejimni, vasıtanı, seviyeni, avanı, yüzni, kün vaqıtını, dört manzaranı, yolnıñ ne qadar bükülgen ve tepeli olğanını ve uzunlığını saylañız; bir grafik yolnı ögünden köstere. Er merhaleniñ yañlışlıq tekşerilgen qısqa `TCS1-…` kodu bar: `--code CODE` yaki `?code=CODE` ile sürüñiz; sabit tertipli on eki saylanğan merhale: `--showcase` olarnı köstere, `--showcase N` birini süre; web nushasında onı köstermek ve bir bağlantı köçürmek içün L basıñız.
- **Şeerler ve trafik qaideleri** — er merhale bulvarlı ve soqaqlı şeerlerden keçe: cepheler, yaya yolları, yaya keçitleri, svetoforlar (yeşil, sarı, qırmızı), yayalar ve sürat çegi. Qırmızı yaqta keçmek, süratni aşırmaq yaki yayağa yol bermemek polisni çağıra (Oñay'da onıñ yerine ceza vaqıttan çıqarıla); yayağa urmaq vaqıtqa ve zarara tüşe.
- **Mesul sürüv fayda bere** — qırmızı yaqta toqtamaq, yol bermek, çekke riayet etmek ve şeerni qaideni bozmadan keçmek hesap, vaqıt ve x3'ke qadar çarpan qazandıra ("YAHŞI SÜRÜCİ", "TEMİZ ŞEER"); er qaide bozuv seriyanı sıfırlay. Sirenası açıq tez yardım yaki yañğın arabasınıñ ozıp keçmesine izin bermek de fayda bere, onı tosmaq qaide bozuvdır.
- **Sıqışıqlıqlar, aylanma yollar ve RadarMap** — baza merhalelerde trafik sıqışıqlığı bar: içinden sürünip keçilgen burmalı boşluqlı turğan sıra (oña kirmek qazadır). Sıqışıqlıqtan evel oñda bir bağlama yolu sizni boş soqaqqa çıqara; HUD'daki yönü yuqarı RadarMap ögüñizdeki yolnı, şeerlerni, qırmızı ile sıqışıqlıqnı, yeşil ile aylanma yolnı, svetofornı ve esas yoldaki sıqışıqlıqnı keçüv vaqıtını çıqış ile qıyaslap köstere.
- **Acil yardım vasıtaları ve vertoletler** — tez yardım ve yañğın arabaları yanıp-sönüvçi yaqtılarnen ozıp keçe; qaza yeri (yaqınlaşqanıñızda yolğa qonğan vertolet, bir tez yardım ve bir yañğın arabası) oñ şeritni tosa ve soldakini açıq qaldıra; trafik vertoleti şeerler ve sıqışıqlıqlar üstünde asılıp tura.
- **Yolda ve kökte hususiy vasıtalar** — trafikni 29 tür bölüşe: tez yardım, yañğın arabası, qar temizleyici, evakuator, yol işleri, süpürgeç, pul taşıyıcı araba, mektep avtobusı, taksi, ordu yük arabası, dondurma arabası, traktor, çöp arabası, şeer avtobusı, yaqıt sisternası, beton qarıştırıcı, poçta arabası, limuzin, kemper ve kuryer motosikleti; ayrıca yolğa kölge tüşüren ve size asla çarpmağan doquz ava vasıtası (yolcı ayvanı, bayraq çeken eki qanatlı ayvan, issi ava şarı, dirijabl, yetkizüv drono, cenk ayvanları, parapleyan, ava tez yardımı, UFO). Er birinde öz körünişi ve sesi bar.
- **Vazifeler, sınav meydanı, park** — bir paket yaki bir yolcı alıñız ve saat tügemezden evel yerine yetkiziñiz; yolda sınav meydanı (eğim, slalom halqaları, bir rampa) ve qapılarnen bildirilgen, er biri bonus töleyten park yerleri bar.
- **Açılğan hızmet vasıtaları** — polis arabası (10 temiz şeer), tez yardım (8 yetkizüv), yañğın arabası (3 kunlük meydan oquv ve 4 sınav meydanı yaki park bonusı), vertolet (ğayrı üçü ve 7 kunlük meydan oquv). Olar trafik qaidelerini bozıp bileler, trafik olarğa yol bere ve vertolet trafik üstünden uça ve yavaşlağanda qona.
- **Tedbirler ve ilâveler** — 7, 10 yaki 15 merhalelik şampionatlar ve memleketniñ sekiz merhalelik turı (`--champ`, `--tour`, kod `TCC1-…`); almaşqan deñiştiricili aftalıq meydan oquv (`--weekly`); ruh içeri ve dışarı aktarıluvı (`--ghost`, `--ghost-export`); start tizilişi, tersine tizilüv ve saylav aylanasılı 8–16 raqipten ibaret körünüvli topar (`--pack`, `--inverted`, `--qualify`); CPU toldurmalı 3–4 oyuncılı bölünğen ekran (`--players`); vertoletniñ yolnı köstergeni yol ayırımları (solda tez, oñda manzaralı); polis arabası ile quvuv; 200'den 2000'ge qadar qıymetli ozuv zinciri; tañgalarnen yañartmalar alınğan garaj (`--garage`, `--buy`); musiqi üslüpleri, mph, tuğma tizilişleri ve gizli boya kodları (`--music`, `--mph`, `--keys`, `--secret`); polis arabası, tez yardım ve yañğın arabası içün sirenalar. Bularnıñ erbiri başlanğıç ekranınıñ **EXTRAS** saifesinde sazlana bile (vasıta ekranında Backspace). Orada kod saası (brauzerde ⌨) şampionat, merhale, ruh, boya sözü, DAILY yaki WEEKLY qabul ete.
- **On eki körgezme merhalesi** — Sabit tertipli, avalı ve kün vaqıtlı saylanğan merhaleler: olarnı --showcase ile kösteriñiz, birini --showcase N ile sürüñiz yaki web nushasını ?showcase=N ile açıñız.

## Dürüstçe qıyaslama

Biz TURBOCURSA'nı 2026 senesi noyabrde tapqanımız açıq çıqışlı ve ticaret psevdo-3B yarış oyunlarınen qıyasladıq. Faktlar umumiy saifelerden alındı; ükümler bizimdir ve kodnı biz yazğanımız içün olarnı bunı közde tutıp oquñız.

- Üstün olğan yerleri: MIT litsenziyası ve ğayrı ögbir oyundan resurs yoq (Cannonball asıl ROM'larnı talap ete ve onıñ libretro yadrosı ticaret içün degil; javascript-racer kiçik bir derslikdir), masaüstü ve brauzer içün bir kod bazası, 8 til, yaqınından 2,5 MB ikilik dosya ve yaqınından 200 avtomatik sınav.
- Rejimler boyunca ticaret retro yarış oyunlarınen bir seviyededir: karyera, şampionatlar, memleket turları, kunlük ve aftalıq meydan oquvlar, ralli, 3–4 oyuncılı bölünğen ekran, ruhlar, merhale tasarımcısı ve on eki saylanğan merhale.
- Yeñilgen yerleri: tasvir ve sanat. Esas tasvir 640×400'dir ve büyütile, vasıtalar sade şekillerdir; Slipstream'niñ cilasından yaki Horizon Chase'niñ 4K körünişinden uzaqtır.
- Yeñilgen yerleri: isbat. Bir müellif ve 2026 senesi noyabrde ilk çıqış, tışarıdan oyun sınayıcıları yoq, ticaret oyunlarınıñ ise minglerce oyuncı yorumı ve yıllarğa sozulğan sazlaması bar.
- Yeñilgen yerleri: merhaleler ve musiqi. Merhalelerniñ çoğı tohumdan yaratıla, ticaret oyunlar ise on-onlarca qol ile tasarlanğan pista ve bestelengen soundtrackler ile çıqa; bizimki sintezlengendir ve aqiqiy dinamiklerde asla eşitilmegen.
- Ögbir ticaret oyunı yaki marka ile bağlantısı yoq ve ögbir kod, resurs yaki ticaret markası köçürilmedi.

1.20.0 nushasınıñ denetlemesi er merhale ve vasıta sınıfı üzerinde düşmancasına kirdi sınavlarını yürüttı ve eki aqiqiy hata tapıldı: 16×10 pikselden kiçik körünüv işleyicini çöktüre edi ve NaN sirena mevqesi stereo qarışımnı bozabile edi. Ekisi de tüzetildi ve sınavlarnen qaplandı.

Hisse qoşmaq içün: CONTRIBUTING.md'ge baqıñız (clean-room qaideleri; oyun sınavı ve eski Linux raportları qarşılana). Bağlılıq litsenziyaları: THIRD_PARTY_LICENSES.md.

## Çegler

- WebAssembly nushası ve yerli ses çıqışı (`--features audio`, cpal) yazuv muitinde qurulıp yaki sınalıp olmadı; olar sarğan mantıq sınavlarnen qaplanğandır. Sintezlengen ses qulaq ile degil, sayı ile tekşerildi.
- Pistalar yaratıla: qıyınlıq tohumğa köre deñişe (%70 gazda bot 60 merhaleniñ 60'ını bitire, %55'te de 60'ınıñ 60'ını, amma yalñız 0,6 san zapas ile).
- Ögbir ticaret oyunınıñ kopiyası degil ve onıñ ile bağlantısı yoq.
- Sürat: yazuv makinesinde yerli release qurulışı er kadrğa yaqınından 13 ms kete (99-ncı persentil 23 ms), şuña köre daa yavaş makineler 60 fps'ten aşağı tüşe bile; brauzer nushası ölçülmedi.
- Memleketler: 196-sı kirsetilgen (193 BMT azası ve Vatikan, Filistin ve Tayvan); arabalardaki bayraq renkleri yaqınlaştırılğandır ve menülerdeki memleket adları yalñız İngiliz tilindedir (web vasıta saylayıcısı brauzerniñ öz tercime etilgen adlarını qullana).
- Karyera: raqipler avtopilotnıñ esas vaqtından simulyasiya etile. Qıyınlıq eğrisi aqiqiy oyuncılarnen degil, sintetik sürücilerle tekşerildi (orta tempo bronza milliy kubokını yeñe, elmas Dünya Kubogında yeñile) ve brauzer karyera saifesi yalñız taqlit etilgen motorğa qarşı sınaldı.
- Qıyınlıq seviyeleri, 19 vasıta sınıfı, manialar ve bonuslar yalñız simulyasiya etilgen sürücilerle ve avtomatik sınavlarnen müvazenelendi, aqiqiy oyuncılarnen degil; müvazeneler makuldır, amma sazlanmağan. Vasıta sprayt'ları sade piksel resimleridir ve kontrol noqtası bayrağı er seviyede ale de "+30" yaza.
- Brauzer nushası aqiqiy WebAssembly motorı ile bunda yalñız başsız (headless) Chromium'da işletildi (aqiqiy telefonlarda degil), yerli ses çıqışı aqiqiy cihazda asla eşitilmedi ve yerli oyun pulti desteği (Linux `/dev/input/js0`) fizik pultnen degil, yalñız onıñ deşifratorı ile sınaldı; ğayrı sistemlerde ale yerli oyun pulti yoq.
- Yaqıt, polis, ayvanlar, zarar ve ralli raqiplerniñ müvazenesi yalñız simulyasiya etilgen sürücilerle tekşerildi, aqiqiy oyuncılarnen degil.
- Şeer, sıqışıqlıq, aylanma yol ve acil yardım vasıtası qaideleri yalñız simulyasiya etilgen sürücilerle müvazenelendi ve sınaldı, aqiqiy oyuncılarnen degil.
- Vazife, sınav meydanı ve park müvazenesi ve açuv eşikleri yalñız simulyasiya etilgen sürücilerle sazlandı, aqiqiy oyuncılarnen degil.
- Yañı tedbirler ve ilâveler yalñız simulyasiya etilgen sürücilerle ve avtomatik tekşermelerle sınaldı: ses (musiqi üslüpleri, sirenalar) tıñlanmadı, fizik oyun pultinde yaki telefonda ögbir şey sınalmadı, müvazene aqiqiy adamlar tarafından oynalmadı ve onlayn rekord cedvelleri server talap etkeni içün kirsetilmedi.
- On eki körgezme merhalesi qasten farqlıdır, amma müellifden ğayrı ögbir kes olarnı oynamadı. Ğayrı oyunlarnen qıyaslama 2026 senesi noyabrde oqulğan umumiy web saifelerine ve öz sınavlarımızğa dayana: ticaret oyunlarnı oynamadıq.

## Litsenziya

MIT — Müellif aqqı (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafika
640x400 yazılım işleyicisi (GPU yoq, bağlılıq yoq): parça-parça yansıtılğan yol, kuneş/ay ile paralaks kök,
yıldızlar, bulutlar ve tizmeler; atmosfer tüman; qoşulıcı parıltı yaqtılandırması (çıralar, LED soñ çıralar, turbo aleveleri);
zerreler (toz, şıpqın, aleve); `src/fx.rs` içinde soñki işleme hattı: radial sürat bulanıqlığı, bloom, xromatik
sapma, viñyet, ACES ton eşleştirmesi, biom başına renk derecelendirmesi, film grenı.
`cargo run --release --example bench` kadr bedelini çıqara.

## Fraktal yaratuv (`src/fractal.rs`)
Er şey başlanğıçta merhale tohumından çıqarıla (resurs yoq):
- devirli qıymet gürültüsi, fBm ve tizmeli çoqfraktallar;
- rekursiv dallanğan ağaçlar (keniş yapraqlı, öz-oşağan dallı iğne yapraqlı, çıplaq ağaçlar), mip-xaritalı
  sprayt'larğa evelden işlengen; fBm ile bozulğan yaqtılanğan qayalar;
- kontrol noqtası bayraqları olaraq Mandelbrot şeritleri (yumuşaq renklendirme);
- saa bükülgen fBm bulutsısı, fBm bulutları, fBm şimal parıltısı perdeleri, qarlı tepeli tizmeli dağ silsileleri;
- yolnıñ özü: bükülmeler, tepeler ve zemin toni fBm nümüneleridir, şuña köre er tekrar sınav yañı pistadır.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` birinci kontrol noqtası bayrağını işley.

## Rejimler, ses, tohumlar
- **Versus (2 oyuncı, bölünğen ekran):** `cargo run --release --features native --bin turbo -- --versus`
  1-nci oyuncı oqlar + Boşluq (turbo), 2-nci oyuncı WASD + Sol Shift. Ekisi içün bir merhale; bitişke birinci yetken yeñe. Web: `?versus`.
- **Kunlük merhale:** `-- --daily` (yaki web `?daily`): bir UTC kününde er kes içün bir tohum. Sabit merhale içün `--seed N` / `?seed=N`.
- **Ses:** tamamen prosedural (`src/audio.rs`): vitesli motor modeli, rüzgâr, yoldan tışarı gürültüsi, turbo ışıldısı, çarpışuv /
  kontrol noqtası / bitiş effektleri, yaratıcı musiqi (biom başına gamma, tempo süratni ardınca bara). Brauzerde
  ilk tuğma basuvında yaki tokunuvda başlana (M = sesni qapat). Yerli oynatuv: `--features audio` (cpal; Linux'ta ALSA işlep çıqaruv dosyaları kerek).
  `cargo run --release --bin dump -- frames 1` ayrıca bot yarışından `frames/audio.wav` yaza.
- Resurslar (fraktal ağaçlar, kök dokuları, Mandelbrot bayraqları) paralel olaraq bir kere yaratıla ve tekrar sınavlar içün keşte saqlana.
