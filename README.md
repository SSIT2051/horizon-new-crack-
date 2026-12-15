<h1 align="center">Horizon Offline Launcher</h1>

<p align="center">
  <b>A launcher for <a href="https://github.com/horizon-rust/horizon">Horizon</a> (Minecraft: Java Edition rewritten in Rust) that plays without a Microsoft account and lets you pick your own jar.</b>
</p>

<p align="center">
  <a href="https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/Horizon-Offline-Launcher-Setup.exe"><b>Download for Windows</b></a> ·
  <a href="#install">Install</a> ·
  <a href="#first-run">First run</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#русский"><b>Русский</b></a>
</p>

<p align="center">
  <a href="https://github.com/SSIT2051/horizon-new-crack-/actions/workflows/launcher.yml"><img src="https://github.com/SSIT2051/horizon-new-crack-/actions/workflows/launcher.yml/badge.svg" alt="Build"></a>
  <img src="https://img.shields.io/badge/Minecraft-Java%2026.3-5D9C3F" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-2A2470" alt="Windows, Linux, macOS">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3B2F7E" alt="MIT"></a>
</p>

<p align="center">
  <img src="docs/media/launcher-play.webp" alt="The launcher's Home page" width="80%">
</p>

## What it is

[Horizon](https://github.com/horizon-rust/horizon) is Minecraft: Java Edition 26.3 rewritten in Rust: its own renderer, world, mobs and redstone, compatible with vanilla worlds. This repository is a fork of it where:

- **No account is required.** Play starts the game offline under your own name, and everything works without one: mods, resource packs, shaders, instances, servers, friends. Microsoft sign-in is optional, only to download Minecraft: Java Edition for a Vanilla or Modded instance and to play online servers.
- **Ely.by accounts work too.** Settings → Account → Ely.by signs in with an Ely.by email or username, or with **Sign in with browser** (OAuth 2.0 device code): Ely.by's own page opens, you confirm, and the launcher keeps and refreshes the token and starts the game with authlib-injector. Ely.by-enabled servers see your Ely.by profile. Microsoft sign-in stays optional, for Java Edition downloads.
- **No data collection.** The launcher sends no telemetry, and every game launch sets `HORIZON_TELEMETRY_URL=off`, so the game's telemetry and its "I'm playing" ping stay off.
- **No Shop or Wardrobe.** The cosmetics shop and wardrobe pages are removed from this fork.
- **No ads.** The Sculk partner banner is gone from the sidebar and the Servers page.
- **Discord Rich Presence.** While the launcher is open, your Discord profile says "In the launcher"; Settings → Launcher turns it off. A running game shows what you play.
- **A wallpaper in one click.** Settings → Appearance → Home background → **Find a wallpaper** fetches a calm Minecraft landscape (or a peaceful picture) and puts it behind Home. Choose your own picture as before.
- **Your own skin and cape.** Pick a skin PNG (classic or slim arms) and a cape PNG in Settings → Account: you wear them in single player and on servers that send no skin of their own.
- **You can pick your own jar.** "Choose jar…" takes a `26.3.jar` from anywhere: TLauncher, your Downloads folder, a USB stick. Without a choice, the launcher finds it by itself in the folders of the official launcher, TLauncher, Prism, MultiMC, Modrinth, AstralRinth, ATLauncher, GDLauncher, Dawn and SKLauncher.
- **Launcher updates come from this repository.** `update-horizon` and the in-app Update button download the latest launcher release from `SSIT2051/horizon-new-crack-` and check its `SHA256SUMS`. An upstream launcher update can't bring the Microsoft account gate back.
- **Game updates come straight from Horizon.** The launcher reads `horizon-rust/horizon`'s Nightly list and installs Horizon's signed build, so a new game or Minecraft version needs no launcher release.
- **A real Windows installer**, or one command on any system, with desktop and Start menu shortcuts.

Everything else works as in Horizon: mods, resource packs, instances, servers, playing with friends by invite code.

> Unofficial. Not affiliated with Mojang, Microsoft or the Horizon authors. No Minecraft files are included: the game needs your own copy of Minecraft: Java Edition 26.3.

## Install

<p align="center">
  <a href="https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/Horizon-Offline-Launcher-Setup.exe"><img src="https://img.shields.io/badge/Download%20for%20Windows-Setup.exe-6C4AE0?style=for-the-badge&logo=windows&logoColor=white" alt="Download for Windows"></a>
</p>

### Windows

1. **[Download `Horizon-Offline-Launcher-Setup.exe`](https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/Horizon-Offline-Launcher-Setup.exe)**.
2. **Run it.** If Windows says "Windows protected your PC", click **More info → Run anyway** (the file just isn't code-signed).
3. **Install → Finish.** The launcher opens by itself; its shortcuts are in the Start menu and, if you ticked it, on the desktop.

No administrator rights needed: it installs for your user only, in `%LOCALAPPDATA%\Programs\HorizonOfflineLauncher`. To remove it: Settings → Apps → Horizon Offline Launcher → Uninstall. Your worlds and settings stay.

<details>
<summary>Without the installer: one command in PowerShell</summary>

Win+X → Terminal, then:

```powershell
$env:HORIZON_REPO = "SSIT2051/horizon-new-crack-"
irm https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/install.ps1 | iex
```

It puts the launcher in the same place, with the same shortcuts.
</details>

### Linux and macOS

```sh
curl -fsSL https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/install.sh | HORIZON_REPO=SSIT2051/horizon-new-crack- sh
```

Then start it with `horizon-offline-launcher`. On Linux it adds itself to the applications menu.

Update later with:

```sh
curl -fsSL https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/update-launcher.sh -o ~/.local/bin/update-horizon
chmod +x ~/.local/bin/update-horizon
update-horizon --check
update-horizon
```

## First run

1. **Have Minecraft 26.3.** If you don't yet, download and start version **26.3** once in any launcher (official, TLauncher, Prism…).
2. **Open Horizon Offline Launcher.** It downloads the latest Horizon by itself.
3. **Press "Prepare"** on the Resources row. The launcher finds your `26.3.jar` and builds the textures and sounds from it: once, in a few minutes. If it can't find the jar, press **"Choose jar…"** and pick `26.3.jar`; it is usually in `.minecraft\versions\26.3\`.
4. **Press "Play".**

Your offline name is changed with the player button at the top right; its skin in Settings → Account.

## Ely.by accounts

Settings → Account → Ely.by: enter your Ely.by email or username and password, or press **Sign in with browser**. The launcher keeps the token, refreshes it, and starts the game with authlib-injector; Ely.by-enabled servers then see your Ely.by profile. No Microsoft account is involved, and offline play still works without any account.

### Ely.by browser sign-in

The browser flow is OAuth 2.0's device code, so no password is typed into Horizon. Press **Sign in with browser**: Ely.by opens in your browser, you confirm, and the launcher gets the session.

To enable it, register a **desktop application** on [account.ely.by](https://account.ely.by/) and copy its client ID. Give it to the launcher as `HORIZON_ELY_CLIENT_ID` or as `"ely_client_id"` in `settings.json`. Desktop clients are public: there is no client secret. The scopes are `account_info minecraft_server_session offline_access`; the access token is the Minecraft session, and the refresh token renews it.

## Settings defaults

`launcher/fork-settings.json` is compiled into the launcher. It holds this fork's defaults, such as keeping 3 old game versions; your own `settings.json` overrides them key by key.

## FAQ

**Will a jar of another version (1.21, say) work?** No. Horizon reproduces 26.3 exactly: its data and network protocol are tied to that version. The launcher checks the file's checksum and says so when the jar isn't the right one.

**Preparing asks for Java.** Preparing needs Java 25. The launcher looks for it in other launchers and downloads it when it finds none. If that fails, install [Java 25](https://adoptium.net/temurin/releases/?version=25) and try again.

**How do I play with friends?** Pause → Friends gives an invite code; LAN works too. Any server that lets players without an account in (`online-mode=false`) works; online-mode servers (Hypixel and the like) check every player's Minecraft license with Mojang and don't.

**Do other players see my skin?** With an Ely.by account, the game sends your Ely.by textures, so Ely.by-enabled servers show your Ely.by skin and cape. Otherwise skins between players go through Mojang's servers, which only take a licensed account's. On servers for players without an account, set yours with the server's skin command (SkinsRestorer: `/skin <name or link>`): everyone sees that one. The skin and cape you pick in the launcher are the ones you see on yourself where the server gives none.

**Do resource packs work?** Yes, as in Horizon: Options → Resource Packs in the game, or the launcher's resource packs page.

**Prepare says "Missing …\libraries\…" or "asks for an original Minecraft installation".** The jar alone isn't enough: the game also needs the libraries and sounds that come with it. Start version **26.3** once in your launcher (TLauncher, Prism, AstralRinth…) until the main menu, then press Prepare again with the jar on "Automatic". A jar you picked by hand takes those files from the launcher folder it is in, or from any launcher that has 26.3.

**The launcher doesn't open.** It leaves `launcher-crash.txt` in `%APPDATA%\horizon-launcher` and says what to do. "Creating DXGI factory" means Windows is older than Windows 10 version 1803: update Windows. "Creating DirectX renderer" means the graphics driver is old: the launcher retries without DirectComposition by itself, and if it still doesn't open, update the driver from Intel's, NVIDIA's or AMD's site.

**Where are my worlds?** Where the official Horizon launcher keeps them: both use the same data folder, so worlds, instances and settings are shared.

**How do I update?** Run `update-horizon` (above), or use Settings → Updates in the launcher. Both follow this repository's latest release and verify `SHA256SUMS`; `--check` only reports. Releases are unsigned while `RELEASE_SIGNING_KEY` is unset, so the launcher accepts their plain `SHA256SUMS` and checks the download's SHA-256 (GitHub serves both over TLS). With the secret set, the same path checks the signature. Game versions still come from the offline fork's releases. Worlds and settings stay.

## Building from source

Windows (needs [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++"):

```powershell
git clone https://github.com/SSIT2051/horizon-new-crack-
cd horizon-new-crack-
powershell -ExecutionPolicy Bypass -File build.ps1
```

`build.ps1` installs Rust when it is missing, finds the Windows SDK's shader compiler `fxc.exe` on any drive, builds the launcher and installs it with shortcuts.

Linux and macOS:

```sh
cd launcher
cargo build --release
./target/release/horizon-launcher
```

Linux needs `libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan-dev libasound2-dev` first.

GitHub Actions builds Windows, Linux and macOS (Apple Silicon and Intel):

- A `launcher@1.4.6` tag: the launcher, with the Windows installer and the install scripts. It becomes the repository's latest release.
- The game is installed straight from Horizon's Nightly (`horizon-rust/horizon`), so a new game or Minecraft version arrives without a launcher release.
- The `launcher-release` workflow runs the launcher tests on every push that changes `launcher/`, tags the next `launcher@X.Y.Z` release and starts its build. There is no automatic merge from the community launcher fork: this repository's launcher is the source, so its offline, Ely.by, no-Shop/Wardrobe, no-ads, Discord Rich Presence and wallpaper changes cannot be overwritten.

Launcher releases are signed when `RELEASE_SIGNING_KEY` is set. Without it they carry a plain `SHA256SUMS`; both `update-horizon` and the in-app updater check that file. Game Nightlies are always Horizon's signed builds.

## How it differs from Horizon

| | Horizon | Horizon Offline Launcher |
|---|---|---|
| Microsoft account | required | optional: Java Edition downloads and online servers |
| Ely.by account | no | optional, browser sign-in |
| Your own skin offline | no | yes, Settings → Account |
| Windows installer | no, a zip | yes, Setup.exe |
| Your own jar file | no, launcher folders only | yes, "Choose jar…" |
| Launcher updates | automatic, from Horizon | automatic from this repository, with the Ely.by and offline patches |
| The game | Horizon releases | the same Horizon Nightlies, installed directly |

The launcher's changes: `launcher/src/account.rs` (Microsoft sign-in removed, plus Ely.by), `launcher/src/ely.rs` (Yggdrasil and the OAuth device flow), `launcher/src/account/session.rs` (session handoff), `launcher/src/java_launch.rs` (authlib-injector), `launcher/src/sources.rs` (`from_jar`), `launcher/src/main.rs` (the UI), `launcher/src/backend.rs` (releases and fork defaults), `launcher/fork-settings.json`. In the game: `crates/horizon-protocol/src/frame.rs` (compressed packets as vanilla reads them), `crates/horizon-client/src/skins.rs` (the offline skin). The installer: `packaging/windows/setup.iss`.

## Credits and license

The game and nearly all of the code are [Horizon](https://github.com/horizon-rust/horizon), by Ludovic Marie and the Horizon contributors. MIT license, see [LICENSE](LICENSE). The game's full documentation: [playhorizon.dev/docs](https://playhorizon.dev/docs/).

---

## Русский

**Horizon Offline Launcher** — лаунчер для [Horizon](https://github.com/horizon-rust/horizon) (Minecraft: Java Edition 26.3, переписанный на Rust) без обязательного аккаунта Microsoft и с выбором своего jar.

<p>
  <a href="https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/Horizon-Offline-Launcher-Setup.exe"><b>Скачать для Windows</b></a> ·
  <a href="#установка">Установка</a> ·
  <a href="#первый-запуск">Первый запуск</a> ·
  <a href="#вопросы">Вопросы</a> ·
  <a href="#what-it-is">English</a>
</p>

### Что это

[Horizon](https://github.com/horizon-rust/horizon) — это Minecraft: Java Edition 26.3, заново написанный на Rust: свои рендер, мир, мобы и редстоун, совместимые с ванильными мирами. Этот репозиторий — его форк, в котором:

- **Аккаунт не нужен.** «Играть» запускает игру офлайн под вашим ником, и без аккаунта работает всё: моды, ресурс-паки, шейдеры, сборки, серверы, друзья. Вход через Microsoft необязателен: он нужен только для скачивания Minecraft: Java Edition (сборки Vanilla или Modded) и игры на онлайн-серверах.
- **Аккаунты Ely.by тоже работают.** «Настройки → Аккаунт → Ely.by» — вход по email или нику Ely.by либо кнопкой **«Войти через браузер»** (OAuth 2.0 device code): открывается страница Ely.by, вы подтверждаете вход, а лаунчер хранит и обновляет токен и запускает игру с authlib-injector. Серверы с Ely.by видят ваш профиль. Вход через Microsoft остаётся необязательным — для скачивания Java Edition.
- **Никакого сбора данных.** Лаунчер ничего не отправляет, а игра запускается с `HORIZON_TELEMETRY_URL=off`, поэтому телеметрия и пинг «I'm playing» тоже выключены.
- **Без магазина и гардероба.** Страницы магазина косметики и гардероба удалены из этого форка.
- **Без рекламы.** Баннер партнёра Sculk убран из боковой панели и со страницы серверов.
- **Discord Rich Presence.** Пока лаунчер открыт, в профиле Discord написано «In the launcher»; выключается в «Настройки → Лаунчер». Запущенная игра показывает, во что вы играете.
- **Обои в один клик.** «Настройки → Внешний вид → Фон главной → **Найти обои**» скачивает спокойный пейзаж Minecraft (или мирную картинку) и ставит его на главную. Свою картинку тоже можно выбрать, как раньше.
- **Свой скин и плащ.** PNG скина (обычные или тонкие руки) и PNG плаща выбираются в «Настройки → Аккаунт»: они видны на вас в одиночной игре и на серверах, которые не дают свой скин.
- **Можно выбрать свой jar.** Кнопка «Выбрать jar…» берёт файл `26.3.jar` откуда угодно: из TLauncher, папки «Загрузки» или с флешки. Без выбора лаунчер сам ищет его в папках официального лаунчера, TLauncher, Prism, MultiMC, Modrinth, AstralRinth, ATLauncher, GDLauncher, Dawn и SKLauncher.
- **Обновления лаунчера — из этого репозитория.** `update-horizon` и кнопка обновления в приложении скачивают последний релиз лаунчера `SSIT2051/horizon-new-crack-` и проверяют `SHA256SUMS`. Обновление из upstream не вернёт обязательный вход Microsoft.
- **Обновления игры — напрямую из Horizon.** Лаунчер читает список Nightly `horizon-rust/horizon` и ставит подписанную сборку Horizon, поэтому новая версия игры или Minecraft не ждёт релиза лаунчера.
- **Настоящий установщик для Windows** или одна команда на любой системе. Ярлыки на рабочем столе и в меню «Пуск» создаются сами.

Всё остальное — как в Horizon: моды, ресурс-паки, сборки, серверы, игра с друзьями по коду.

> Неофициальный проект, не связан с Mojang, Microsoft и авторами Horizon. Файлов Minecraft здесь нет: игре нужен ваш собственный Minecraft: Java Edition 26.3.

### Установка

<p align="center">
  <a href="https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/Horizon-Offline-Launcher-Setup.exe"><img src="https://img.shields.io/badge/%D0%A1%D0%BA%D0%B0%D1%87%D0%B0%D1%82%D1%8C%20%D0%B4%D0%BB%D1%8F%20Windows-Setup.exe-6C4AE0?style=for-the-badge&logo=windows&logoColor=white" alt="Скачать для Windows"></a>
</p>

**Windows**

1. **[Скачайте `Horizon-Offline-Launcher-Setup.exe`](https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/Horizon-Offline-Launcher-Setup.exe)**.
2. **Запустите его.** Если Windows покажет «Windows защитила ваш компьютер», нажмите **«Подробнее» → «Выполнить в любом случае»** (файл просто не подписан сертификатом).
3. **«Установить» → «Завершить».** Лаунчер откроется сам; ярлыки — в меню «Пуск» и, если отметили галочку, на рабочем столе.

Права администратора не нужны: установка только для вашего пользователя, в `%LOCALAPPDATA%\Programs\HorizonOfflineLauncher`. Удалить: «Параметры» → «Приложения» → Horizon Offline Launcher → «Удалить». Миры и настройки останутся.

<details>
<summary>Без установщика: одна команда в PowerShell</summary>

Win+X → «Терминал», затем:

```powershell
$env:HORIZON_REPO = "SSIT2051/horizon-new-crack-"
irm https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/install.ps1 | iex
```

Лаунчер встанет в то же место, с теми же ярлыками.
</details>

**Linux и macOS:**

```sh
curl -fsSL https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/install.sh | HORIZON_REPO=SSIT2051/horizon-new-crack- sh
```

После установки лаунчер запускается командой `horizon-offline-launcher`. На Linux он сам добавит себя в меню приложений.

Обновление потом:

```sh
curl -fsSL https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/update-launcher.sh -o ~/.local/bin/update-horizon
chmod +x ~/.local/bin/update-horizon
update-horizon --check
update-horizon
```

### Первый запуск

1. **Нужен Minecraft 26.3.** Если его ещё нет, скачайте и один раз запустите версию **26.3** в любом лаунчере (официальном, TLauncher, Prism и т. д.).
2. **Откройте Horizon Offline Launcher.** Он сам скачает последнюю версию Horizon.
3. **Нажмите «Подготовить»** в строке «Ресурсы». Лаунчер найдёт ваш `26.3.jar` и соберёт из него текстуры и звуки. Это делается один раз и занимает несколько минут. Если jar не нашёлся, нажмите **«Выбрать jar…»** и укажите файл `26.3.jar`; обычно он лежит в `.minecraft\versions\26.3\`.
4. **Нажмите «Играть».**

Ник для офлайн-игры меняется вверху справа, кнопкой с именем игрока, а его скин — в «Настройки → Аккаунт».

### Аккаунт Ely.by

«Настройки → Аккаунт → Ely.by»: введите email или ник Ely.by и пароль либо нажмите **«Войти через браузер»**. Лаунчер хранит токен, обновляет его и запускает игру с authlib-injector; серверы с Ely.by видят ваш профиль Ely.by. Аккаунт Microsoft не нужен, а офлайн-игра по-прежнему работает без любого аккаунта.

### Вход через браузер Ely.by

Вход идёт по OAuth 2.0 device code, поэтому пароль в Horizon вводить не нужно. Нажмите **«Войти через браузер»**: откроется страница Ely.by, вы подтвердите вход, и лаунчер получит сессию.

Чтобы это работало, зарегистрируйте **десктопное приложение** на [account.ely.by](https://account.ely.by/) и скопируйте его client ID. Укажите его лаунчеру в `HORIZON_ELY_CLIENT_ID` или в `"ely_client_id"` в `settings.json`. Десктопные клиенты публичные: client secret не нужен. Права: `account_info minecraft_server_session offline_access`; access token — это сессия Minecraft, refresh token её продлевает.

### Настройки по умолчанию

`launcher/fork-settings.json` встраивается в лаунчер. В нём значения по умолчанию этого форка, например хранить 3 старые версии игры; ваш `settings.json` перекрывает их по ключам.

### Вопросы

**Подойдёт jar другой версии, например 1.21?** Нет. Horizon воспроизводит именно 26.3, его данные и сетевой протокол привязаны к этой версии. Лаунчер проверяет контрольную сумму файла и, если jar не тот, прямо говорит об этом.

**«Подготовка» просит Java.** Для подготовки нужна Java 25. Лаунчер ищет её у других лаунчеров и, если не находит, скачивает сам. Если не вышло, установите [Java 25](https://adoptium.net/temurin/releases/?version=25) и повторите.

**Как играть с друзьями?** Пауза → «Друзья» даёт код приглашения, LAN тоже работает. Подходит любой сервер, который пускает игроков без аккаунта (`online-mode=false`). Серверы с online-mode (Hypixel и подобные) проверяют лицензию каждого игрока у Mojang и не пустят.

**Видят ли другие мой скин?** С аккаунтом Ely.by игра отправляет текстуры Ely.by, поэтому серверы с Ely.by показывают ваш скин и плащ Ely.by. Иначе скины между игроками раздают серверы Mojang, а туда загружается только скин лицензии. На серверах для игроков без аккаунта ставьте скин командой сервера (SkinsRestorer: `/skin <ник или ссылка>`) — его увидят все. Скин и плащ из лаунчера — те, что вы видите на себе там, где сервер не дал свой.

**Ресурс-паки работают?** Да, как в Horizon: «Настройки → Пакеты ресурсов» в игре или страница ресурс-паков в лаунчере.

**Prepare пишет «Missing …\libraries\…» или «нужна оригинальная установка Minecraft».** Одного jar мало: игре нужны ещё библиотеки и звуки, которые лаунчер скачивает вместе с ним. Один раз запустите версию **26.3** в своём лаунчере (TLauncher, Prism, AstralRinth…) до главного меню, потом снова нажмите Prepare с jar на «Автоматически». Выбранный вручную jar берёт эти файлы из папки лаунчера, где он лежит, или из любого лаунчера, где есть 26.3.

**Лаунчер не открывается.** Он оставляет `launcher-crash.txt` в `%APPDATA%\horizon-launcher` и пишет, что делать. «Creating DXGI factory» — Windows старше Windows 10 версии 1803: обновите Windows. «Creating DirectX renderer» — старый драйвер видеокарты: лаунчер сам пробует ещё раз без DirectComposition, а если всё равно не открылся, обновите драйвер с сайта Intel, NVIDIA или AMD.

**Где мои миры?** Там же, где у официального лаунчера Horizon: обе программы используют одну папку данных, так что миры, сборки и настройки общие.

**Как обновиться?** Запустите `update-horizon` (выше) или кнопку «Проверить» в настройках. Оба варианта берут последний релиз этого репозитория и проверяют `SHA256SUMS`; `--check` только показывает. Пока `RELEASE_SIGNING_KEY` не задан, релизы не подписаны, поэтому лаунчер принимает обычный `SHA256SUMS` и сверяет SHA-256 загрузки (GitHub отдаёт оба файла по TLS). С заданным секретом проверяется подпись. Версии игры по-прежнему берутся из релизов офлайн-форка. Миры и настройки останутся.

### Сборка из исходников

Windows (нужны [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) с «Разработкой классических приложений на C++»):

```powershell
git clone https://github.com/SSIT2051/horizon-new-crack-
cd horizon-new-crack-
powershell -ExecutionPolicy Bypass -File build.ps1
```

`build.ps1` сам поставит Rust, если его нет, найдёт компилятор шейдеров `fxc.exe` из Windows SDK на любом диске, соберёт лаунчер и установит его с ярлыками.

Linux и macOS:

```sh
cd launcher
cargo build --release
./target/release/horizon-launcher
```

На Linux перед сборкой нужны пакеты `libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan-dev libasound2-dev`.

GitHub Actions собирает Windows, Linux и macOS (Apple Silicon и Intel):

- Тег `launcher@1.4.6` — лаунчер, с установщиком для Windows и скриптами установки. Становится последним релизом репозитория.
- Игра ставится напрямую из Nightly Horizon (`horizon-rust/horizon`), поэтому новая версия игры или Minecraft приходит без релиза лаунчера.
- Workflow `launcher-release` запускает тесты лаунчера при каждом пуше, меняющем `launcher/`, ставит следующий тег `launcher@X.Y.Z` и запускает сборку. Автоматического слияния с форком сообщества больше нет: лаунчер этого репозитория — источник, поэтому его изменения (офлайн, Ely.by, без магазина/гардероба, без рекламы, Discord Rich Presence и обои) не могут быть перезаписаны.

Релизы лаунчера подписываются при секрете `RELEASE_SIGNING_KEY`. Без него они несут обычный `SHA256SUMS`; `update-horizon` и встроенное обновление проверяют этот файл. Nightly игры всегда подписаны Horizon.

### Чем отличается от Horizon

| | Horizon | Horizon Offline Launcher |
|---|---|---|
| Аккаунт Microsoft | обязателен | удалён |
| Аккаунт Ely.by | нет | по желанию, вход через браузер |
| Свой скин без аккаунта | нет | да, «Настройки → Аккаунт» |
| Установщик для Windows | нет, zip | да, Setup.exe |
| Свой jar-файл | нет, только папки лаунчеров | да, кнопка «Выбрать jar…» |
| Обновление лаунчера | само, из Horizon | само через `update-horizon`, из этого репозитория |
| Игра | релизы Horizon | те же Nightly Horizon, ставятся напрямую |

Изменения лаунчера: `launcher/src/account.rs` (вход через Microsoft убран, плюс Ely.by), `launcher/src/ely.rs` (Yggdrasil и OAuth device flow), `launcher/src/account/session.rs` (передача сессии), `launcher/src/java_launch.rs` (authlib-injector), `launcher/src/sources.rs` (`from_jar`), `launcher/src/main.rs` (интерфейс), `launcher/src/backend.rs` (релизы и настройки форка), `launcher/fork-settings.json`. В игре: `crates/horizon-protocol/src/frame.rs` (сжатые пакеты читаются как в ванилле), `crates/horizon-client/src/skins.rs` (офлайн-скин). Установщик: `packaging/windows/setup.iss`.

### Благодарности и лицензия

Игра и почти весь код — [Horizon](https://github.com/horizon-rust/horizon) от Ludovic Marie и участников проекта. Лицензия MIT, см. [LICENSE](LICENSE). Подробная документация по игре: [playhorizon.dev/docs](https://playhorizon.dev/docs/).
