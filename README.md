# Prihlasovanie na odborové dni

Webová aplikácia na prihlasovanie žiakov na odborové dni SOŠ Elektrotechnickej.
Rodič vyplní formulár a vyberie si v každom turnuse jeden termín. Správca prihlášky
potvrdzuje, exportuje do Excelu a v administrácii nastavuje termíny.

Všetko, čo sa mení zo školského roka na školský rok (odbory, termíny, turnusy, kapacity,
heslo správcu), sa nastavuje v administrácii. Nie je potrebné nič meniť v kóde ani v databáze.

![Prihlasovacia stránka](docs/screenshots/01-prihlasovanie.png)

## Pre správcu

Administrácia je na adrese `/admin/login`.

- **Prihlásenia** (`/admin/manage`): zoznam prihlášok, potvrdzovanie, mazanie, export do
  Excelu a zapnutie alebo vypnutie prihlasovania.
- **Nastavenia termínov** (`/admin/settings`): odbory, termíny a turnusy, zmena hesla a
  vymazanie všetkých prihlášok.

![Nastavenia termínov](docs/screenshots/02-nastavenia.png)

### Postup pre nový školský rok

1. Na stránke **Prihlásenia** si stiahnite minuloročné prihlásenia do Excelu.
2. V **Nastaveniach termínov** dole vymažte všetky prihlásenia (treba napísať `VYMAZAŤ`).
3. Upravte odbory a termíny. Termín sa dá upraviť, skopírovať (napr. do ďalšieho turnusu)
   alebo zmazať. Termín, na ktorý sú prihlásení žiaci, sa zmazať nedá, kým sa nezmažú ich
   prihlášky.
4. Na stránke **Prihlásenia** zapnite prihlasovanie.

Turnus je len číslo pri termíne. Rozsah dátumov turnusu (napr. „1. turnus (26.1.2027 -
30.1.2027)“) sa na prihlasovacej stránke vypočíta automaticky z jeho termínov. Turnusov
môže byť ľubovoľne veľa.

![Pridanie termínu](docs/screenshots/03-pridat-termin.png)

### Zabudnuté heslo

Heslo sa mení v Nastaveniach termínov (sekcia Zmena hesla). Nové heslo sa uloží do
databázy a má prednosť pred heslom z konfigurácie.

Ak heslo zabudnete, niekto s prístupom k databáze (napr. cez phpMyAdmin na porte 8081)
musí v tabuľke `settings` zmazať riadok `admin_password_hash`. Potom opäť platí pôvodné
heslo z konfigurácie (`ADMIN_PASSWORD_HASH`).

## Inštalácia

### Docker (odporúčané)

```sh
cp .env.example .env   # vyplňte heslá a ADMIN_PASSWORD_HASH
docker compose up -d --build
```

Aplikácia beží na porte 8080, phpMyAdmin na porte 8081. Databázové migrácie sa spustia
automaticky pri štarte.

Hash hesla správcu (bcrypt) vytvoríte napríklad takto:

```sh
htpasswd -bnBC 12 "" 'vase-heslo' | tr -d ':\n'
```

V `.env` dajte hash do jednoduchých úvodzoviek, inak Docker Compose pokazí znaky `$`.

### Bez Dockeru

`./build_release.sh` vytvorí `soselh-registration-release.zip` so serverom, frontendom a
vzorovým `Config.toml`. Na serveri treba MariaDB/MySQL a knižnicu `libmysqlclient`.
Rozbaľte archív, vyplňte `Config.toml` a spustite `start.sh`.

### Konfigurácia

Hodnoty sa čítajú z `Config.toml` alebo z premenných prostredia (tie majú prednosť).

| `Config.toml`         | Premenná prostredia   | Predvolené | Význam                                   |
| --------------------- | --------------------- | ---------- | ---------------------------------------- |
| `database_url`        | `DATABASE_URL`        | –          | `mysql://user:heslo@host/databaza`       |
| `admin_password_hash` | `ADMIN_PASSWORD_HASH` | –          | bcrypt hash úvodného hesla správcu       |
| `rocket_port`         | `ROCKET_PORT`         | `8000`     | port servera                             |
| `rocket_address`      | `ROCKET_ADDRESS`      | `0.0.0.0`  | adresa servera                           |
| `static_dir`          | `STATIC_DIR`          | `static`   | priečinok so zostaveným frontendom       |
| `admin_session_hours` | `ADMIN_SESSION_HOURS` | `12`       | po koľkých hodinách sa správca odhlási   |

## Vývoj

- `backend/`: Rust (Rocket, Diesel, MariaDB). Migrácie sú v `backend/migrations/` a
  spúšťajú sa automaticky.
- `frontend/`: Astro + Tailwind. `npm run dev` pre vývoj, `npm run build` pre zostavenie.
