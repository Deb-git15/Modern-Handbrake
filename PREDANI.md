# Předání – kde jsme skončili

## Projekt
- Repo **Deb-git15/HandBrake-Modern** (větev `main`): kopie zdrojového kódu HandBrake (upstream commit `6f8286e`, bez historie, není to fork) + návrh nového moderního UI.
- Licence GPL, projekt musí zůstat open source.
- Zatím se dělá **jen design** (klikací HTML maketa). Propojení s jádrem HandBrake ještě není.

## Soubory
- `design/app.html`: **hlavní maketa** celé aplikace podle náčrtů uživatele. Jeden HTML soubor bez knihoven.
- `design/01-paper.html`, `02-drop.html`, `03-studio.html`, `index.html`: první tři návrhy a rozcestník (už nejsou hlavní).
- `ZMENY.md`: log změn (co, jak, výsledek, commit). **Po každé povedené změně doplnit záznam nahoru.**
- `CLAUDE.md`: pravidla pro Clauda.

## Co maketa umí
- **Lišta:** Zdroj (nabídka: soubor, složka, DVD/Blu-ray, naposledy otevřené), Přidat do fronty, zelené Začít kódovat (mění se na Zastavit), Fronta (vysouvací panel vpravo).
- **Záložky** (vlevo seznam nastavení s hodnotou, vpravo detail):
  - **Základ:** info o videu, formát MP4 / MKV / WebM, metadata, rychlý start, kapitoly, cesta výstupu, velký náhled s časovou osou.
  - **Rozměry:** ořez, změna velikosti (ponechat / zmenšit / zvětšit), limit rozlišení, metoda škálování (procesor + grafika: Vulkan Lanczos, CUDA Lanczos, EWA Lanczos), poměr stran. Náčrtek „zdroj → výstup“ je dole uprostřed.
  - **Filtry:** všechny filtry HandBrake (odšumění včetně NLMeans na grafice, doostření, prokládání, detelecine, bloky, barvy, otočení), síla posuvníkem, ladění, porovnání před/po.
  - **Video:** kodek (jen podle detekovaného hardwaru), snímková frekvence, kvalita (RF / bitrate), barevná hloubka (8/10-bit, zachovat HDR / HDR10+ nebo převést na SDR s mapováním tónů), rychlost (bez superfast), profil/úroveň/ladění.
  - **Audio:** jen tolik stop, kolik má zdroj; originál bez úprav (passthru), AAC, Opus, AC3, E-AC3, FLAC, MP3; bitrate, kanály, vzorkování, zesílení, DRC.
- **Stavový řádek:** bez kódování jen tenká čára, po najetí myší vyjede, jde připnout (uloženo v localStorage). Při kódování: filmový pás snímků, %, zbývá, fps teď, fps průměr.
- **„i“ s nápovědou** u každého nastavení (ne u panelu O videu). U modelů a kodeků vysvětluje, jak fungují.
- **Čárky zátěže CPU / GPU / RAM** na dlaždicích: 1 zelená, 2 oranžové, 3 červené. Legenda záměrně není.
- **Hardware uživatele:** výchozí hlavní PC (AMD Ryzen 5 7600X + RTX 3080, NVENC jen H.265/H.264), notebook přes `#notebook` na konci adresy (Intel Core i5-12450H + RTX 4060 Laptop s AV1 + Intel UHD s QSV).

## Přání uživatele k designu
- Česky, stručně. **Žádné texty, které vysvětlují samozřejmé věci.** Vysvětlení patří do „i“.
- Styl: chladná šedá, jediný akcent zelená `#1E9E57`, písmo Instrument Sans. Žádný krémový podklad, patkové nadpisy ani mono popisky.
- Uživatel má skilly `minimalist-ui`, `ponytail`, `frontend-design`.

## Otevřené věci
- Chybí náčrty **zdroj.jpg, fronta.jpg, kodovani.jpg**. Zdroj, Fronta a detail kódování jsou zatím navržené bez nich.
- **Na později (jádro, ne design):** odšumění a škálování na grafice. FFmpeg má `nlmeans_vulkan` / `nlmeans_opencl`, `libplacebo` a `scale_cuda`, musí se doprogramovat do `libhb`. Celá cesta na grafice: dekódování → odšumění → NVENC. Testovat bude uživatel na RTX 3080 / 4060 (v cloudu GPU není).
- Mapování tónů HDR → SDR HandBrake pravděpodobně zatím nemá, v maketě je jen jako návrh.

## Jak testovat
- Playwright + Chromium: otevřít `file:///.../design/app.html`, proklikat záložky, hlídat chyby v konzoli, prohlédnout screenshoty.
- Screenshoty ukládat do scratchpadu, ne do repa.
