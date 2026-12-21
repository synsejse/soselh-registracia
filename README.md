# Prihlasovanie na odborové dni

Webová aplikácia na prihlasovanie žiakov na odborové dni SOŠ Elektrotechnickej.
Rodič vyplní formulár a vyberie si v každom turnuse jeden termín. Správca prihlášky
potvrdzuje, exportuje do Excelu a v administrácii nastavuje termíny.

Všetko, čo sa mení zo školského roka na školský rok (odbory, termíny, turnusy, kapacity),
sa nastavuje v administrácii. Nie je potrebné nič meniť v kóde ani v databáze.

![Prihlasovacia stránka](docs/screenshots/01-prihlasovanie.png)

## Pre správcu

Administrácia je na adrese `/admin/login`.

- **Prihlásenia** (`/admin/manage`): zoznam prihlášok, potvrdzovanie, mazanie, export do
  Excelu a zapnutie alebo vypnutie prihlasovania.
- **Nastavenia termínov** (`/admin/settings`): odbory, termíny a turnusy a vymazanie
  všetkých prihlášok.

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

### Heslo správcu

Heslo sa nastavuje iba v konfigurácii servera ako bcrypt hash v `ADMIN_PASSWORD_HASH`
(súbor `.env` alebo `Config.toml`, pozri [Inštalácia](#inštalácia)). V administrácii sa
zmeniť nedá. Po zmene hashu treba aplikáciu reštartovať.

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

### Bez Dockeru (Linux x86_64)

Hotový balík `soselh-registration-linux-x86_64.zip` (server, frontend, vzorový
`Config.toml` a `start.sh`) zostavuje GitHub Actions
([`.github/workflows/build.yml`](.github/workflows/build.yml)):

- **Vydanie:** po pushnutí tagu, napr. `git tag v1.0.0 && git push origin v1.0.0`, sa
  vytvorí [GitHub Release](../../releases) s priloženým zip súborom.
- **Testovacie zostavenie:** každý push do `main` a každý pull request zostaví balík. Nájdete
  ho v záložke *Actions* pri danom behu, v časti *Artifacts*.

Balík beží na Debiane 12+ a Ubuntu 22.04+. Na serveri treba MariaDB/MySQL a knižnice:

```sh
sudo apt install libmariadb3 libssl3
```

Rozbaľte archív, vyplňte `Config.toml` (alebo nastavte premenné prostredia) a spustite
`start.sh`.

### Konfigurácia

Hodnoty sa čítajú z `Config.toml` alebo z premenných prostredia (tie majú prednosť).

| `Config.toml`         | Premenná prostredia   | Predvolené | Význam                                   |
| --------------------- | --------------------- | ---------- | ---------------------------------------- |
| `database_url`        | `DATABASE_URL`        | –          | `mysql://user:heslo@host/databaza`       |
| `admin_password_hash` | `ADMIN_PASSWORD_HASH` | –          | bcrypt hash hesla správcu                |
| `rocket_port`         | `ROCKET_PORT`         | `8000`     | port servera                             |
| `rocket_address`      | `ROCKET_ADDRESS`      | `0.0.0.0`  | adresa servera                           |
| `static_dir`          | `STATIC_DIR`          | `static`   | priečinok so zostaveným frontendom       |
| `admin_session_hours` | `ADMIN_SESSION_HOURS` | `12`       | po koľkých hodinách sa správca odhlási   |

## Vývoj

- `backend/`: Rust (Rocket, Diesel, MariaDB). Migrácie sú v `backend/migrations/` a
  spúšťajú sa automaticky.
- `frontend/`: Astro + Tailwind. `npm run dev` pre vývoj, `npm run build` pre zostavenie.
