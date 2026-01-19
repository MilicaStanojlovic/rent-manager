# 🏠 RentManager

### Digitalna platforma za upravljanje odnosom stanodavac–podstanar

---

## 📌 Tip teme

**Samostalno definisana tema sa jasnim osloncem na mikroservisnu arhitekturu.**
Tema je projektovana tako da u potpunosti zadovoljava zahteve projektnog zadatka na predmetu NTP, uz planirana proširenja koja omogućavaju izradu diplomskog rada.
Tema **se prijavljuje kao samostalno definisana** kako bi se ostavio prostor za:

* funkcionalna i arhitektonska proširenja
* istraživački doprinos
* izradu diplomskog rada

---

## 🧩 1. Uvod i motivacija

Izdavanje nekretnina je veoma rasprostranjena praksa, ali se u velikom broju slučajeva i dalje oslanja na **neformalne i neorganizovane procese**.
Ugovori se često čuvaju lokalno ili u papirnom obliku, evidencija uplata se vodi ručno, dok se prijava kvarova i komunikacija između stanodavca i podstanara odvija putem poruka i poziva, bez centralizovane evidencije i istorije.

Ovakav način rada dovodi do:

* ❌ nesporazuma oko uplata i obaveza
* ❌ gubitka dokumentacije
* ❌ nepostojanja dokaza o izvršenim obavezama
* ❌ nedostatka transparentnosti i poverenja

**RentManager** ima za cilj da digitalizuje i centralizuje ovaj proces kroz moderan web sistem.

---

## 🎯 2. Problem koji se rešava

Glavni problemi koje sistem adresira su:

* 📄 Neorganizovano čuvanje ugovora o zakupu
* 💸 Ručno i nepouzdano praćenje uplata i dugovanja
* 🔧 Neefikasna prijava i praćenje kvarova
* 🕒 Nepostojanje istorije promena i događaja
* 🔐 Nejasna prava i odgovornosti korisnika

---

## 💡 3. Predlog rešenja

RentManager je **web aplikacija zasnovana na mikroservisnoj arhitekturi** koja omogućava:

* digitalnu evidenciju ugovora o zakupu
* praćenje mesečnih obaveza i uplata
* slanje email notifikacija (npr. kreiranje/istek ugovora, rokovi i kašnjenja uplata, promena statusa kvara, nove poruke/aktivnosti)
* prijavu i praćenje kvarova
* transparentnu komunikaciju između strana
* auditabilnu istoriju svih događaja

Sistem je dizajniran kao **generičko i višekorisničko rešenje** koje može koristiti veliki broj nezavisnih korisnika.

---

## 👥 4. Korisničke uloge

* 🏠 **LANDLORD** – stanodavac
* 👤 **TENANT** – podstanar
* 🛡️ **SYSTEM_ADMIN** – administrator sistema

Uloge definišu dozvole, dok se **pristup konkretnim podacima ostvaruje isključivo kroz ugovorni odnos**, čime se sprečava neovlašćen pristup.

---

## 📄 5. Digitalni ugovori

Sistem omogućava:

* generisanje ugovora u **PDF formatu** na osnovu šablona
* upload potpisane verzije ugovora
* verzionisanje dokumenata
* čuvanje hash vrednosti i audit trail


---

## 💰 6. Evidencija uplata i obaveza

RentManager modeluje:

* mesečne obaveze (kirija, režije)
* fiksne i promenljive iznose
* rokove plaćanja
* evidenciju uplata (sa dokazima – slike / dokumenti)

Sistem omogućava pregled:

* izmirenih obaveza
* kašnjenja
* ukupnog dugovanja po periodu

---

## 🔧 7. Prijava kvarova i zahteva

Podstanari mogu:

* prijaviti kvar ili zahtev
* pratiti status (prijavljeno → u obradi → rešeno)

Sve promene statusa se beleže u **istoriji događaja**.

---

## 🧱 8. Arhitektura sistema

Sistem je projektovan kao **mikroservisna aplikacija** sa jasnom podelom odgovornosti.

### 🧩 Predloženi mikroservisi:

* 🔐 **Auth Service** – autentifikacija i autorizacija (JWT, Role-Based Access Control)
* 🏠 **Property & Contract Service** – nekretnine i ugovori
* 💸 **Payments Service** – obaveze i uplate
* 🔧 **Maintenance Service** – kvarovi i zahtevi
* 📧 **Notification Service** – email notifikacije (šabloni, slanje, retry, log/status isporuke)

Ostali servisi emituju događaje (npr. kašnjenje uplate, promena statusa kvara), a Notification Service šalje odgovarajuće email-ove.

Svaki servis poseduje:

* sopstvenu bazu podataka
* REST API
* jasno definisan domen

---

## 🛠️ 9. Tehnologije

### ⚙️ Backend

* **Rust** (obavezno)
* Axum (web framework)

### 🗄️ Baza podataka

* PostgreSQL (po servisu)

### 🎨 Frontend

* Web aplikacija (npr. Angular)

### 🧠 Opciono (proširenje)

* Python modul za analitiku i predikciju kašnjenja uplata

---

## 🧪 10. Planirani dodatni zahtevi

### ➕ Dodatne funkcionalnosti:

* 📄 Generisanje PDF dokumenata
* 🖼️ Rad sa slikama (dokazi uplata, dokumenti)

### 🚀 Napredni zahtevi:

* 📜 Event sourcing (istorija događaja)
* ili 🧠 CQRS / analitika

---

## 🎓 11. Proširenja za diplomski rad

* napredni arhitektonski šabloni (CQRS, event sourcing)
* AI modul za predikciju problema sa plaćanjem
* detaljna analitika i izveštaji

