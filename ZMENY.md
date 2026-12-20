# Log změn – HandBrake Modern

Každá povedená změna má tři části: **co se změnilo**, **jak se to udělalo** a **výsledek**.
Nejnovější změny jsou nahoře.

---

## 2026-12-20 – Dolní lišta zůstává vidět i s otevřenou frontou
Commit: zatím není

**Co se změnilo**
- Při kódování (nebo když je připnutá) dolní lišta zůstane nahoře i po otevření fronty. Dřív ji fronta překryla.

**Jak**
- Fronta končí nad lištou, výšku lišty hlídá `ResizeObserver` v proměnné `--bar-h`.

**Výsledek**
- Vyzkoušeno v aplikaci při skutečném kódování, Pozastavit jde kliknout i s otevřenou frontou.

---

## 2026-12-20 – Funkční aplikace
Commit: 2613666 (hotový návrh), 417e3c8 (úklid), 53f2e22 (aplikace)

**Co se změnilo**
- Z návrhu je skutečná aplikace pro Windows: `Aplikace\HandBrake Modern.exe`. Otevře soubor, složku i přetažené video, ukáže skutečné údaje a obrázky, kóduje frontu, umí pozastavit, zastavit a udělat 15s ukázku.
- Porovnání filtrů Před/Po ukazuje skutečný výsledek filtru.
- Nabídka kodeků se řídí tím, co počítač opravdu umí. Odhad rychlosti se zpřesní po každém dokončeném videu.
- Existující soubor se nikdy nepřepíše, nový dostane číslo. Nedokončený soubor se smaže.
- Z nabídky zmizelo, co motor neumí: metody škálování, odšumění na grafice, mapování BT.2390. Přepis řeči je označený jako nehotový. Odšumění je na začátku vypnuté.
- **Smazáno** (2 403 souborů, zůstávají v historii gitu): zdrojový kód a staré vzhledy HandBrake (`.github`, `contrib`, `graphics`, `gtk`, `libhb`, `macosx`, `make`, `pkg`, `preset`, `scripts`, `test`, `win`, `configure`, `.gitmodules`), jeho dokumenty (AUTHORS, CODE_OF_CONDUCT, CONTRIBUTING, NEWS, README.markdown, SECURITY, THANKS, TRANSLATION) a první návrhy `01-paper`, `02-drop`, `03-studio`, `index`.

**Jak**
- `App.cs` (.NET 10, WebView2) zobrazí `app.html` a spouští oficiální HandBrakeCLI 1.11.2. Přepínače skládá `jobArgs()` a `filterArgs()` v `app.html`. Motor stáhne a ověří sestavení.
- Písmo je přibalené, aplikace nepotřebuje internet.

**Výsledek**
- Vyzkoušeno na notebooku na skutečných videích: všech 9 kodeků (8 i 10 bitů), zvuk, titulky, otočení, HDR, WebM, chybné soubory a zavření uprostřed kódování.
- Nevyzkoušeno: DVD a Blu-ray, grafika AMD, HDR10+ a Dolby Vision, dlouhá videa.


---

## 2026-12-20 – Profesionální režim, kodek v názvu a opravy
Commit: 2613666

**Co se změnilo**
- **Profesionální režim** v nastavení (výchozí zapnutý). Vypnutý schová technické volby a místo RF 24 nebo medium píše Dobrá a Střední. Technická volba zůstane vidět, když už je změněná.
- **Kodek v názvu** (Základ, Výstup): přidá na konec názvu kodek a kvalitu, třeba `video_AV1-35.mp4`. Lomítko Windows v názvu souboru nedovolí.
- **Uložit jako** má ikonu složky, která otevře výběr složky. Cesta i název jdou přepsat a zůstanou.
- **Filtry:** porovnání Před/Po má posuvník a u vypnutého filtru se neukazuje. Otočený obraz se už ořezává správně.
- **Rozměry:** volby velikosti jsou pod sebou, u metody škálování není náčrtek rozměrů.
- **Titulky:** tlačítko Vybrat model tam, kde model chybí.
- Pryč jsou Naposledy otevřené a zbytečná „i“ (nadpisy panelů, Uložit jako, Model, Režim, dolní lišta). Vybrat určité je uprostřed nabídky.
- **Opravy:** Zastavit se ptá „Opravdu?“, přepis řeči bez modelu, klíče nebo adresy nejde spustit, u záložek není posuvník, dolní lišta je v malém okně nízká a hlášky se přes ni nepíšou, „Vypnuto“ je čitelné.

**Jak**
- `pro()` a `simple()` schovávají řádky s `pro:true`, `qualityName()` a `speedName()` převádějí čísla na slova. `missing()` a `ready()` hlídají přepis řeči. `outName()` a `setPath()` skládají a čtou cestu.

**Výsledek**
- Otestováno v prohlížeči v obou režimech a ve třech velikostech okna, bez chyb v konzoli. Systémové okno pro výběr složky se testovalo jen náhradou.
- Pro jádro: prohlížeč prozradí jen název vybrané složky, celou cestu ukáže až hotová aplikace. Odhad velikosti a času je v maketě jen vzorec.

---

## 2026-12-20 – Sluníčko a měsíček
Commit: 2613666

**Co se změnilo**
- Noční režim se v nastavení přepíná sluníčkem a měsíčkem místo políčka. „i“ u něj není, je to jasné i bez něj.

**Jak**
- Pořád je to zaškrtávátko (`.sw input`), jen vypadá jako přepínač, takže funguje i z klávesnice.

**Výsledek**
- Otestováno v prohlížeči v obou režimech, bez chyb v konzoli.

---

## 2026-12-20 – Noční režim a změna modelu
Commit: 2613666

**Co se změnilo**
- V nastavení (ozubené kolečko) je přepínač **Noční režim**. Volba se pamatuje.
- Po vybrání modelu zůstane jeden řádek s cestou k souboru a tlačítkem **Změnit** pro případ, že byl vybraný špatný soubor.

**Jak**
- Tmavé barvy jsou v `:root.dark`, přepíná je `UI.dark` v `hbm-ui`. Nové proměnné: `--inv` (bublina, toast), `--bar` (dolní lišta), `--on-ink` (text na `--ink`). Krátký skript v hlavičce nastaví režim hned, aby stránka při startu neblikla bíle.

**Výsledek**
- Otestováno v prohlížeči v obou režimech, i po obnovení stránky. Bez chyb v konzoli.
- Pro jádro: aplikace musí po vybrání zkontrolovat, jestli je to opravdu model, a hned to říct.

---

## 2026-12-20 – Mazání ve frontě, čistší záložky
Commit: 2613666

**Co se změnilo**
- Ve frontě má každé video tlačítko **Odebrat** a dole je **Smazat celou frontu**. Smazání celé fronty nebo právě kódovaného videa se potvrzuje druhým klikem.
- Po odebrání právě kódovaného videa se začne kódovat další.
- Ze záložek zmizela čísla (Audio 1/3, Filtry 1).
- Návod ke stažení modelu po vybrání souboru zmizí.

**Jak**
- `removeJob()` a `nextJob()`. Při kódování se už nepřekresluje celý seznam, jen pruh průběhu, jinak by se klik na Odebrat ztrácel.

**Výsledek**
- Otestováno v prohlížeči: odebrání čekajícího i kódovaného videa, smazání celé fronty, dokončení a přechod na další. Bez chyb v konzoli.
- Pro jádro: cestu k modelu si musí aplikace pamatovat, maketa ji po obnovení stránky zapomene.

---

## 2026-12-20 – Vysvětlivky pro laika a stažení modelů
Commit: 2613666

**Co se změnilo**
- „i“ mají i jednotlivé volby v přepínačích (třeba Stopa ve videu, Soubor SRT, MP4, 10-bit) a všechny popisky v Titulcích. Texty jsou bez odborných slov a říkají, co vybrat, když nevíš.
- Modely nejsou součástí aplikace. Po výběru modelu v počítači se ukáže návod: odkaz ke stažení, velikost a výběr souboru. Dokud chybí, je to vidět v levém seznamu.
- U online služeb je odkaz, kde získat API klíč.

**Jak**
- Texty voleb jsou v `OPT` pod klíčem „nastavení:hodnota“, `seg()` je přidá samo. Odkazy na modely jsou v `DL`, na klíče v `KEYURL`.

**Výsledek**
- Automaticky prošlé všechny záložky: žádný popisek ani přepínač bez „i“. Odkazy odpovídají, bez chyb v konzoli. Výběr souboru maketa jen simuluje.
- Pro jádro: Parakeet je ve formátu `.nemo`, možná bude potřeba jiný formát podle toho, čím se bude spouštět.

---

## 2026-12-20 – Záložka Titulky s přepisem řeči
Commit: 2613666

**Co se změnilo**
- Nová záložka **Titulky**: titulky ze zdroje (nepřenášet, přenést, vypálit), přepis řeči, kdo mluví, jazyk a výstup (stopa ve videu, SRT, vypálit).
- Přepis jde v počítači (Parakeet TDT 0.6B v3, Whisper large-v3-turbo, Whisper large-v3), přes službu s vlastním API klíčem (ElevenLabs, Soniox, AssemblyAI, Deepgram) nebo přes vlastní server.
- Mluvčí se rozliší a označí jménem nebo barvou, jména se dopisují ručně.
- Čárky zátěže mají jen modely v počítači, online služby a vlastní server ne.
- Titulky jsou i jako část presetu. Zelená čára průběhu je dvakrát tlustší (8 px).

**Jak**
- Nastavení je v `S.t`, seznam modelů v `ASR`. API klíče jsou jen v paměti (`KEYS`), neukládají se do `localStorage` ani do presetů.
- Modely ověřené na webu 20. 12. 2026. Vynechané: OpenAI `gpt-4o-transcribe-diarize` (končí 26. 2. 2027) a Voxtral (čeština není v seznamu jazyků).

**Výsledek**
- Otestováno v prohlížeči: všechny volby, oddělené klíče služeb, jména v ukázce, zdroj bez titulků. Bez chyb v konzoli.
- Je to jen maketa, nic se nepřepisuje ani neodesílá. Pro jádro: FFmpeg 8 má filtr `whisper`, rozlišení mluvčích by se muselo doprogramovat (pyannote Community-1).

---

## 2026-12-20 – Zelená čára průběhu s procenty
Commit: 2613666

**Co se změnilo**
- Při kódování roste pod filmovým pásem v dolní liště zelená čára. Procenta jsou na jejím konci a posouvají se s ní.

**Jak**
- `#head` má místo polohy šířku podle průběhu. Do 20 % jsou procenta vpravo od konce čáry, potom vlevo, aby se vešla.

**Výsledek**
- Otestováno v prohlížeči na 4, 63 a 99 %, bez chyb v konzoli.

---

## 2026-12-20 – Presety po částech
Commit: 2613666

**Co se změnilo**
- V horní liště je tlačítko **Presety**. Uložit současné nastavení se zeptá na název a na části: Rozměry, Filtry, Video, Audio, Výstup.
- Klik na název použije celý preset, klik na část jen ji. Tak jde vzít audio z jednoho a video z druhého a výsledek uložit jako nový preset.
- Tmavě jsou části, které odpovídají současnému nastavení. Stejný název preset přepíše (tlačítko se změní na Přepsat), smazání se potvrzuje druhým klikem.

**Jak**
- Objekt `PARTS` říká, jak každou část načíst, přizpůsobit a použít. Presety jsou v `localStorage` (`hbm-presets`).
- `fit` přizpůsobí preset zdroji a počítači: automatický ořez a počet stop podle videa, kanály podle stopy. Kodek, který počítač neumí, nahradí x265.

**Výsledek**
- Otestováno v prohlížeči: uložení vybraných částí, kombinace dvou presetů, přepsání, smazání a použití audia na všech třech zdrojích. Bez chyb v konzoli. AV1 NVENC z notebooku se na hlavním PC správně nahradí x265.

---

## 2026-12-20 – Stejný pohyb u všech ovládacích prvků
Commit: 2613666

**Co se změnilo**
- Přepínače (třeba Vzorkovací frekvence, Kanály, formát), štítky i dlaždice mají stejný pohyb: zvýraznění přejede z předchozí volby na novou.
- Posuvníky plynule dojedou na zvolenou hodnotu, i po kliknutí do dráhy.
- Zaškrtávátka mají vlastní vzhled a plynulé zaškrtnutí. Varování a nově zobrazené posuvníky se prolnou.

**Jak**
- Zvýraznění je vrstva `::before` na vybrané volbě. `motion()` ji posune z místa, které si zapamatoval `snap()`.
- Posuvník má `--v` (skutečná hodnota) a `--p` (animovaná). Táhlo se o rozdíl posune přes `cqw`.

**Výsledek**
- Automaticky proklikáno 26 přepnutí voleb ve všech záložkách, u všech se zvýraznění posunulo. Posuvník a zaškrtávátko ověřené zvlášť, bez chyb v konzoli.

---

## 2026-12-20 – Plynulé animace
Commit: 2613666

**Co se změnilo**
- Při přepnutí záložky se podtržení posune a obsah jemně najede. Při výběru v levém seznamu se posune zelený proužek a prolne se detail.
- Nabídky, fronta a ztmavení pozadí se plynule otevírají i zavírají. Tlačítka a dlaždice reagují na najetí a stisk.
- Obnovení výchozí velikosti je plynulé, tažení úchytem zůstává okamžité. Počet u Fronty po přidání krátce poskočí.

**Jak**
- `render()` staví obsah znovu, proto si `snap()` před ním zapamatuje polohu výběru a `motion()` ho po něm posune. Animuje se jen to, co se opravdu změnilo.
- Nabídky používají `@starting-style` a `allow-discrete`, velikosti registrované proměnné přes `@property`.
- Animace trvají 0,2 až 0,4 s. Kdo má ve Windows vypnuté animace, neuvidí žádné.

**Výsledek**
- Otestováno v prohlížeči: záložky, seznam, dlaždice, nabídka, fronta a obnovení velikosti. Bez chyb v konzoli.

---

## 2026-12-20 – Nastavení: velikost částí a vypínání nápovědy
Commit: 2613666

**Co se změnilo**
- Úplně vpravo v horní liště je ozubené kolečko s panelem Nastavení.
- **Zobrazit:** jde vypnout nápověda „i“ a čárky zátěže CPU, GPU a RAM.
- **Měnit velikost:** pro horní lištu, dolní lištu, levý seznam a frontu jde zvlášť povolit úchyt, za který se velikost mění tažením. Výchozí stav je vypnuto.
- Dvojklik na úchyt vrátí výchozí velikost jedné části, Obnovit výchozí velikosti vrátí všechny.

**Jak**
- Velikosti jsou CSS proměnné `--top`, `--strip`, `--side` a `--queue`. Meze jsou v objektu `PANES`, přepínače zobrazení v `SHOW`.
- Vše se ukládá do `localStorage` (`hbm-ui`). Úchyty jdou ovládat i šipkami. V úzkém okně (do 900 px) jsou skryté.
- Na úchytu je zakázané výchozí chování myši. Prohlížeč jinak začal přetahovat označený obsah a tažení skončilo dřív.

**Výsledek**
- Otestováno v prohlížeči: tažení všech čtyř částí, meze, šipka, dvojklik, obnovení, vypnutí úchytu, skrytí „i“ a čárek a uložení po obnovení stránky. Bez chyb v konzoli.

---

## 2026-12-20 – Přidat do fronty: první video, všechno, nebo určité
Commit: 2613666

**Co se změnilo**
- Když je u zdroje vybráno víc videí, tlačítko Přidat do fronty otevře nabídku **První video** / **Všechno vybrané** / **Vybrat určité** (seznam k zaškrtnutí). Při jednom videu přidá rovnou.
- U názvu zdroje je vidět, kolik videí je vybráno.

**Jak**
- Výběr u zdroje je v `S.picked`. Dialogy maketa simuluje: Otevřít soubor vybere dvě videa, Otevřít složku tři, Naposledy otevřené jedno. Po spuštění jsou vybraná tři.
- `jobFor()` vytvoří úlohu pro každé video se stejným nastavením. Automatický ořez a počet zvukových stop se berou podle daného videa.

**Výsledek**
- Otestováno v prohlížeči: první video, všechna tři, zaškrtnutá videa, jedno video bez nabídky, zavření klávesou Esc. Nastavení se přidáním nezmění.

---

## 2026-12-19 – 10-bit režim a HDR
Commit `3e5c024`

**Co se změnilo**
- V záložce Video přibyla položka **Barevná hloubka**: přepínač 8-bit / 10-bit.
- U HDR zdroje jde vybrat **Zachovat HDR** (HDR10 / HDR10+) nebo **Převést na SDR** s mapováním tónů (Hable, Reinhard, Mobius, BT.2390).
- Při zachování HDR jde přenést dynamická metadata HDR10+ (Dolby Vision je připravené, zkušební zdroj ho nemá).
- Samostatná dlaždice „H.265 10-bit“ zmizela. 10-bit je teď volba u každého kodeku, který ho umí.

**Jak**
- Funkce `can10()` (10-bit umí všechno kromě hardwarového H.264), `canHDR()` (H.265, AV1, VP9), `canDyn()` (dynamická metadata jen x265 a SVT-AV1), `effDepth()` a `hdrKeep()`.
- Volba uživatele se pamatuje. Když kodek 10-bit neumí, použije se 8-bit a ukáže se varování. Po přepnutí zpět na schopný kodek se 10-bit vrátí.
- U HDR zdroje se 10-bit zapne automaticky. Software v 10 bitech kóduje v odhadu o 12 % pomaleji.
- Opravena chyba ve stylech: zaškrtávátka přímo v bloku měla políčko a text pod sebou (`.block > label:not(.check)`).

**Výsledek**
- Otestováno: x265 se zachováním HDR10+, převod na SDR, NVENC H.264 (10-bit zakázaný s varováním), NVENC AV1 (HDR ano, dynamická metadata ne), SDR zdroj (jen přepínač bitů). Bez chyb v konzoli.
- Upozornění: současný HandBrake mapování tónů z HDR na SDR v nastavení nemá. Tahle část je zatím jen v maketě.

---

## 2026-12-19 – Pryč legenda zátěže
Commit `be6dad7`

**Co se změnilo**
- Řádek „Zátěž: 1 nízká, 2 střední, 3 vysoká…“ zmizel ze záložek Video a Filtry (v Rozměrech už nebyl). Čárky v dlaždicích zůstaly.

**Jak**
- Z `design/app.html` se odstranila konstanta `LEGEND`, její použití a styly `.legend`.

**Výsledek**
- Otestováno v prohlížeči na obou profilech hardwaru, bez chyb v konzoli.

---

## 2026-12-19 – Kodeky podle hardwaru, pryč samozřejmé texty
Commit `35cba6e`

**Co se změnilo**
- V záložce Video se ukazují jen kodeky, které počítač opravdu umí. U skupiny je název procesoru nebo grafiky.
- Pryč jsou vysvětlující texty, které popisovaly samozřejmé věci (úvodní věty pod nadpisy, popisky pod zaškrtávátky, nápovědy pod volbami).
- Čárky zátěže už nepřetékají z dlaždic.

**Jak**
- Do `design/app.html` přibyl objekt `HW` se dvěma profily: hlavní PC (Ryzen 5 7600X + RTX 3080) a notebook (Core i5-12450H + RTX 4060 Laptop + Intel UHD). Funkce `codecGroups()` vyfiltruje skupiny a kodeky podle profilu. Notebook se zapne přidáním `#notebook` na konec adresy.
- Texty se odstranily regulárními výrazy (`.lede`, `.hint`, popisky v `label.check`). Zůstaly jen texty s konkrétními čísly: doporučené RF s odhadem velikosti a odhad rychlosti.
- Ukazatel zátěže dostal `flex-wrap`, menší mezery a užší čárky. Dlaždice mají minimální šířku 190 px.

**Výsledek**
- Hlavní PC: Procesor + NVENC jen s H.265 a H.264 (3080 neumí kódovat AV1). AMF a QSV zmizely.
- Notebook: Procesor + NVENC s AV1, H.265, H.264 + Quick Sync s H.265, H.264.
- Otestováno v prohlížeči (Playwright) na obou profilech a ve všech záložkách, bez chyb v konzoli.

---

## 2026-12-19 – Škálování a odšumění na grafice, bez legendy v Rozměrech
Commit `c8324de`

**Co se změnilo**
- V metodě škálování přibyla skupina Grafika: Lanczos (Vulkan), CUDA Lanczos a pro zvětšení EWA Lanczos.
- U odšumění přibyl model NLMeans na grafice.
- V záložce Rozměry už není legenda k čárkám zátěže.

**Jak**
- `SCALE_DOWN` a `SCALE_UP` dostaly položky s příznakem `gpu`. Při vykreslení se rozdělí do skupin Procesor a Grafika.
- Ke každé nové položce přibylo vysvětlení a zátěž v objektu `HOW`.
- Při úpravě se rozbilo HTML (o jeden zavírací `div` navíc) a náčrtek rozlišení vypadl z panelu. Opraveno doplněním obalového `div`.

**Výsledek**
- Funguje v maketě. Současný HandBrake tyhle GPU filtry nemá. Musely by se doprogramovat do jádra (`libhb`) přes filtry FFmpeg `libplacebo`, `scale_cuda` a `nlmeans_vulkan` / `nlmeans_opencl`.

---

## 2026-12-19 – Vysvětlení modelů, zátěž CPU/GPU/RAM, bez superfast
Commit `ece9ae7`

**Co se změnilo**
- Každý model a kodek má „i“, které vysvětlí, jak funguje (škálování, filtry, kodeky, formáty zvuku).
- Pod každým modelem jsou čárky zátěže CPU, GPU a RAM: 1 zelená, 2 oranžové, 3 červené, šedá znamená, že se daná část nepoužívá.
- Z rychlosti kódování u x264/x265 zmizel preset superfast.
- U panelu O videu jsou „i“ pryč.

**Jak**
- Nový objekt `HOW` (vysvětlení + zátěž) a funkce `load()` a `tileX()`, které přidají „i“ a čárky do dlaždic.
- Kliknutí na „i“ uvnitř dlaždice se zachytí, takže dlaždici nevybere.

**Výsledek**
- Otestováno v prohlížeči, bez chyb. Hodnoty zátěže jsou odhad podle náročnosti algoritmů, ne měření.

---

## 2026-12-19 – Skrývací stavový řádek a nápověda „i“
Commit `81f0786`

**Co se změnilo**
- Když se nekóduje, stavový řádek je jen tenká čára. Po najetí myší vyjede. Tlačítko Připnout ho nechá otevřený.
- Ke každému nastavení přibylo „i“ s nápovědou po najetí myší.

**Jak**
- Řádek je v obalu `.barwrap` s neviditelnou zónou 12 px nad čárou. Výška se animuje přes `max-height`. Připnutí se ukládá do `localStorage`.
- Nápovědy jsou ve slovníku `TIPS`. Jeden plovoucí prvek `#tip` se zobrazuje u „i“ pod myší nebo při focusu z klávesnice.

**Výsledek**
- Otestováno: řádek se schovává a vyjíždí, připnutí přežije obnovení stránky, klik na „i“ nepřepne zaškrtávátko.

---

## 2026-12-19 – Rozměry: náčrtek rozlišení dole uprostřed
Commit `c24a31b`

**Co se změnilo**
- Náčrtek „3840 × 2160 → 1920 × 1080“ je vycentrovaný a úplně dole v panelu.

**Jak**
- Panel s detailem je flex sloupec s minimální výškou okna a náčrtek má `margin-top: auto`.

**Výsledek**
- Ověřeno na screenshotu.

---

## 2026-12-19 – Maketa celé aplikace podle náčrtů
Commit `6038ca6`

**Co se změnilo**
- Nový soubor `design/app.html`: lišta (Zdroj, Přidat do fronty, Začít kódovat, Fronta), záložky Základ, Rozměry, Filtry, Video, Audio a stavový řádek.

**Jak**
- Jeden HTML soubor bez knihoven. Písmo Instrument Sans, jediný akcent zelená z náčrtu.
- Každá záložka: vlevo seznam nastavení, vpravo detail vybrané položky.
- Ukazatel průběhu je filmový pás ze snímků videa. Kódování se simuluje.

**Výsledek**
- Proklikáno v prohlížeči, bez chyb. Náčrty Zdroj, Fronta a Kódování nepřišly, tyhle části jsou navržené bez nich.

---

## 2026-12-19 – Tři první HTML návrhy
Commit `a467544`

**Co se změnilo**
- Ve složce `design/` přibyly návrhy Paper, Drop a Studio a rozcestník `index.html`.

**Jak**
- Podle skillu minimalist-ui. Při kontrole screenshotů se opravily dvě chyby: neviditelné karty v návrhu Drop a prázdné místo v náhledu v návrhu Paper.

**Výsledek**
- Funkční klikací makety.

---

## 2026-12-19 – Import zdrojového kódu HandBrake
Commit `f7a86bc`

**Co se změnilo**
- Do repa se nahrál zdrojový kód HandBrake.

**Jak**
- Mělký klon `HandBrake/HandBrake` (commit `6f8286e`), soubory zkopírované bez historie a nahrané jedním commitem. Fork přes GitHub nešel, protože session neměla platný GitHub token.

**Výsledek**
- Kód je v repu. Není to fork, takže novinky z originálu se samy nepřenesou.
