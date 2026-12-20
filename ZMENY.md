# Log změn – HandBrake Modern

Každá povedená změna má tři části: **co se změnilo**, **jak se to udělalo** a **výsledek**.
Nejnovější změny jsou nahoře.

---

## 2026-12-20 – Nový web, hlavně anglicky
Commit: cec54b3

**Co se změnilo**
- Web má nový vzhled: co to je, proč to vzniklo, v čem je lepší a v čem ne. Hlavní stránka je anglicky, česká je na `/cs/`.
- Přepínač na webu ukazuje stejné nastavení běžnými slovy a odborně. Snímky jsou nové, v obou jazycích, úvodní i v nočním režimu.
- README je anglicky.

**Jak**
- Obě stránky sdílejí `docs/style.css`. Text se mění v `docs/index.html` i `docs/cs/index.html`.

**Výsledek**
- Na šířce počítače i mobilu se vejde bez posouvání do stran, funguje světle i tmavě a bez JavaScriptu.

---

## 2026-12-20 – Angličtina a verze 0.2
Commit: a649a8a

**Co se změnilo**
- Aplikace je i v angličtině. Při úplně prvním spuštění se zeptá na jazyk, pak jde přepnout v nastavení, i během kódování. Kdo už aplikaci používá, tomu zůstane čeština bez ptaní.
- Web i README začínají tím, že je převod moderní, rychlý a jednoduchý.
- Instalátor se řídí jazykem Windows (čeština nebo angličtina).

**Jak**
- Anglické texty jsou v `en.js`, klíčem je přesné české znění. `app.html` je dosadí až do hotové stránky, takže uložené presety fungují v obou jazycích. Nový český text potřebuje i řádek v `en.js`.
- Ikona u hodin a systémová okna dostanou jazyk od stránky příkazem `lang`.

**Výsledek**
- Průchod všemi kartami, filtry, kodeky a hláškami v angličtině nenašel žádný český text. Přepnutí tam i zpět nemění nastavení pro motor.

---

## 2026-12-20 – Webová stránka
Commit: f42d938

**Co se změnilo**
- Přibyla stránka o aplikaci: co to je, proč vznikla, proč ji používat a jak začít.

**Jak**
- Je ve složce `docs`, GitHub Pages ji zveřejní z větve main. Titulek, popis a otázky míří na hledání „HandBrake Modern“ a převod videa v češtině.

**Výsledek**
- Na šířce počítače i mobilu se vejde bez posouvání do stran.

---

## 2026-12-20 – Portable a instalační verze
Commit: 37e1839

**Co se změnilo**
- Když je vedle programu složka `Data`, aplikace ukládá nastavení, presety i log do ní. Složku s programem jde přenést třeba na flashce i s nastavením.
- Instalátor přidá aplikaci do nabídky Start a jde normálně odinstalovat. Nechce heslo správce.

**Jak**
- Složku `Data` hledá `App.cs` při startu. Obě verze sestaví `vydat.ps1` do `bin\vydani`, instalátor popisuje `instalator.iss` (Inno Setup 6). Potřebují .NET 10 Desktop Runtime.

**Výsledek**
- Po přesunutí složky nastavení zůstalo a mimo ni se neuložilo žádné nastavení ani log.
- Instalace, spuštění, kódování, přeinstalování i odinstalování prošly. Zapnutý Smart App Control instalátor blokuje, protože není podepsaný.

---

## 2026-12-20 – Ořez při otočení se zrcadlením
Commit: 184cb33

**Co se změnilo**
- Otočení o 90° nebo 270° spolu se zrcadlením ořízne správné strany. Dřív ořízlo opačné, a to i u automatického ořezu nestejných pruhů.

**Jak**
- Motor nejdřív zrcadlí a až pak otáčí. `jobArgs()` v `app.html` teď strany ořezu přesouvá ve stejném pořadí.

**Výsledek**
- Všech 8 kombinací otočení a zrcadlení s ořezem odpovídá originálu.

---

## 2026-12-20 – Verze 0.1: log a opravy chyb
Commit: fe303dc

**Co se změnilo**
- Aplikace si píše log: co dělala, chyby a základní údaje o otevřených videích. V nastavení jde otevřít, najít a smazat. Zůstává jen v počítači.
- Pozastavit a Zastavit reagují na každé kliknutí. Dřív se během kódování většina kliknutí ztratila (zachytilo se 6 a 8 z 25).
- Když první vybrané video nemělo zvuk, ostatní ve frontě o něj přišla. Teď ho mají.
- Preset uložený u videa bez zvuku už nerozbije nabídku presetů.
- Preset s WebM převede zvuk na Opus. Dřív video zůstalo bez zvuku.
- Kliknutí hned po přepsání názvu se neztratí a Ctrl+Enter použije rozepsaný název.
- Když hotový soubor drží třeba antivirus, aplikace počká a v nejhorším ho nechá pod dočasným jménem. Dřív by ho smazala.
- Po pauze sedí odhad zbývajícího času.

**Jak**
- Log je `%LOCALAPPDATA%\HandBrakeModern\log.txt`, píše ho `Log()` v `App.cs` a `log()` v `app.html`. Cesta k uživatelské složce se nahrazuje `~`. Nad 1 MB zůstane jen posledních 2000 řádků.
- `renderStatus()` už tlačítko nevytváří znovu. `render()` počká, dokud je stisknuté tlačítko myši. Výchozí zvuk dělá `audioFor()`, zvuk pro WebM hlídá `webmAudio()`.

**Výsledek**
- Pozastavit i Zastavit 25 z 25 kliknutí. Zakódovalo se všech 21 zkoušených kombinací kodeku, formátu, zvuku a filtrů. Po pádu aplikace nezůstane běžet motor.

---

## 2026-12-20 – Zavírání, běh na pozadí a oznámení
Commit: fe303dc

**Co se změnilo**
- Křížek se při kódování nebo s čekající frontou zeptá: červené Zavřít, šedé Zůstat. Varování jde vypnout v nastavení.
- Nová volba Nechat běžet na pozadí (výchozí vypnuto): okno zmizí, kódování jede dál a aplikace je jako ikona vedle hodin.
- Když fronta doběhne a okno není v popředí, přijde oznámení. Jde vypnout.
- Druhé spuštění aplikace otevře už běžící okno, i to schované.

**Jak**
- O zavření rozhoduje `closeAsked()` v `app.html` a vrací `hide`, `ask` nebo `quit`. `App.cs` to jen provede. Když stránka do 3 s neodpoví, okno jde zavřít i tak. Rozhodování a texty jsou ve stránce kvůli budoucí verzi pro Linux.

**Výsledek**
- Vyzkoušeno: zavření bez práce, varování a obě tlačítka, vypnuté varování, dokončení dvou videí na pozadí, obě oznámení, druhé spuštění. Po zavření nezůstal běžet žádný motor ani nedokončený soubor.

---

## 2026-12-20 – Dvě videa z fronty najednou
Commit: fe303dc

**Co se změnilo**
- Z fronty se kódují dvě videa zároveň. Jde to vypnout v nastavení (Kódování → Dvě videa najednou), výchozí je zapnuto. V profesionálním režimu jde místo dvou zvolit i 3 nebo 4.
- Týká se jen x265 se stálou kvalitou, výstupu do Full HD, zdroje ze souboru a procesoru s aspoň 8 vlákny. Ostatní jde po jednom.
- Pauza a Zastavit platí pro obě videa, Odebrat ve frontě jen pro to jedno.

**Jak**
- V `App.cs` má každé kódování vlastní záznam v `encodes` a průběh nese jeho číslo. V `app.html` jsou běžící videa v `S.runs`, lišta ukazuje první. `nextJob()` přidá další, když to jde (`pairable`), až do počtu `UI.many`. Rychlost se z dvojic neučí, odhad času by se zkreslil.

**Výsledek** (notebook, čtyři 15s videa Full HD, x265 medium RF 24, pauzy 30 s)
- Samotný motor: 88,2 → 75,7 s a 76,3 → 68,8 s. V aplikaci: 114,6 → 91,6 a 88,8 s (po jednom změřeno jen jednou). Čekat se dá 10–20 %.
- Velikost se liší nejvýš o 0,6 %, SSIM je prakticky stejné. Paměť zhruba 2,4 GB místo 1,2 GB. Tři a čtyři videa najednou už nic nepřidala.

---

## 2026-12-20 – Zrychlení
Commit: fe303dc

**Co se změnilo**
- **x265** zpracovává víc snímků najednou a lépe využije procesor. Kodek, kvalita i rychlostní preset zůstaly stejné.
- Video se otevře s 10 náhledy, zbylé se načtou na pozadí. Víc souborů se načítá po čtyřech najednou.
- Porovnání filtrů Před/Po spouští motor jen jednou.

**Jak**
- `frame-threads=8` v `jobArgs()` jen pro x265 se stálou kvalitou a procesor s aspoň 8 vlákny. `morePics()` dočte náhledy, `sample` vrací krátké video, které okno ukáže přímo.

**Výsledek** (notebook, krátká videa)
- Kódování x265 medium RF 24, vždy třikrát: 15,4 → 14,8 s (Full HD), 17,9 → 16,6 s (1024 × 576), u HDR videa beze změny. Pozdější test s 15s videem ve Full HD rozdíl neukázal (18,3 a 18,2 s). Velikost souborů je stejná, PSNR a SSIM u prvních dvou taky.
- Otevření videa: 3,3 → 1,9 s. Otevření čtyř videí: 9,8 → 2,3 s. Náhled filtru: 5,0 → 3,7 s.

---

## 2026-12-20 – Dolní lišta zůstává vidět i s otevřenou frontou
Commit: d317b39

**Co se změnilo**
- Při kódování (nebo když je připnutá) dolní lišta zůstane nahoře i po otevření fronty. Dřív ji fronta překryla.

**Jak**
- Fronta končí nad lištou, výšku lišty hlídá `ResizeObserver` v proměnné `--bar-h`.

**Výsledek**
- Vyzkoušeno v aplikaci při skutečném kódování, Pozastavit jde kliknout i s otevřenou frontou.

---

## 2026-12-20 – Funkční aplikace
Commit: d01b874 (hotový návrh), 775a83c (úklid), 2788113 (aplikace)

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
Commit: d01b874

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
Commit: d01b874

**Co se změnilo**
- Noční režim se v nastavení přepíná sluníčkem a měsíčkem místo políčka. „i“ u něj není, je to jasné i bez něj.

**Jak**
- Pořád je to zaškrtávátko (`.sw input`), jen vypadá jako přepínač, takže funguje i z klávesnice.

**Výsledek**
- Otestováno v prohlížeči v obou režimech, bez chyb v konzoli.

---

## 2026-12-20 – Noční režim a změna modelu
Commit: d01b874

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
Commit: d01b874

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
Commit: d01b874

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
Commit: d01b874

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
Commit: d01b874

**Co se změnilo**
- Při kódování roste pod filmovým pásem v dolní liště zelená čára. Procenta jsou na jejím konci a posouvají se s ní.

**Jak**
- `#head` má místo polohy šířku podle průběhu. Do 20 % jsou procenta vpravo od konce čáry, potom vlevo, aby se vešla.

**Výsledek**
- Otestováno v prohlížeči na 4, 63 a 99 %, bez chyb v konzoli.

---

## 2026-12-20 – Presety po částech
Commit: d01b874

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
Commit: d01b874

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
Commit: d01b874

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
Commit: d01b874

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
Commit: d01b874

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
Commit `173d3d6`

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
Commit `80d659a`

**Co se změnilo**
- Řádek „Zátěž: 1 nízká, 2 střední, 3 vysoká…“ zmizel ze záložek Video a Filtry (v Rozměrech už nebyl). Čárky v dlaždicích zůstaly.

**Jak**
- Z `design/app.html` se odstranila konstanta `LEGEND`, její použití a styly `.legend`.

**Výsledek**
- Otestováno v prohlížeči na obou profilech hardwaru, bez chyb v konzoli.

---

## 2026-12-19 – Kodeky podle hardwaru, pryč samozřejmé texty
Commit `d084473`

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
Commit `c9aa046`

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
Commit `74a8b17`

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
Commit `fd7f3f1`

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
Commit `06853af`

**Co se změnilo**
- Náčrtek „3840 × 2160 → 1920 × 1080“ je vycentrovaný a úplně dole v panelu.

**Jak**
- Panel s detailem je flex sloupec s minimální výškou okna a náčrtek má `margin-top: auto`.

**Výsledek**
- Ověřeno na screenshotu.

---

## 2026-12-19 – Maketa celé aplikace podle náčrtů
Commit `c8380b4`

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
Commit `0cf5161`

**Co se změnilo**
- Ve složce `design/` přibyly návrhy Paper, Drop a Studio a rozcestník `index.html`.

**Jak**
- Podle skillu minimalist-ui. Při kontrole screenshotů se opravily dvě chyby: neviditelné karty v návrhu Drop a prázdné místo v náhledu v návrhu Paper.

**Výsledek**
- Funkční klikací makety.

---

## 2026-12-19 – Import zdrojového kódu HandBrake
Commit `fe480c5`

**Co se změnilo**
- Do repa se nahrál zdrojový kód HandBrake.

**Jak**
- Mělký klon `HandBrake/HandBrake` (commit `6f8286e`), soubory zkopírované bez historie a nahrané jedním commitem. Fork přes GitHub nešel, protože session neměla platný GitHub token.

**Výsledek**
- Kód je v repu. Není to fork, takže novinky z originálu se samy nepřenesou.
