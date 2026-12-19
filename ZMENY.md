# Log změn – HandBrake Modern

Každá povedená změna má tři části: **co se změnilo**, **jak se to udělalo** a **výsledek**.
Nejnovější změny jsou nahoře.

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
