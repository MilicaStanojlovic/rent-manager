# 🐾 PetLink — A Platform for Finding Lost Pets  
### 🔐 Chip Verification • 🤝 Trusted Partners • 🌍 Community Support

---

## 1. 🧩 Problem Description
The loss of pets is a common problem, and the recovery process is often inefficient because information is scattered across multiple channels (📱 social networks, 📄 advertisements, 🏥 veterinary clinics, 🐶 pet shops).  
A finder often has no **safe way** to contact the owner, while the owner lacks **reliable confirmation** that the finder has actually found their specific pet.  

Additionally, veterinary clinics and pet shops are frequently the **first contact point** for found animals, yet they lack a standardized workflow for reporting and confirming chip data.

---

## 2. 🎯 Solution Goals
The goal is to develop a **web-based platform** that:

- 🐕 allows owners to register pets (including microchip numbers) and activate **“Lost Mode”**
- 📍 enables finders to report a found pet and initiate contact **without exposing private data**
- 🤝 introduces **partner accounts** (veterinary clinics / pet shops) that can confirm chip scans (*“trusted scan”*)
- 🌱 supports future **community-driven features** (dog walking / volunteer search teams) as a bachelor thesis extension

---

## 3. ✨ Contribution / Originality
Unlike traditional *pet finder* solutions, **PetLink** introduces:

- 🔒 **Secure contact (privacy-first):**  
  The finder submits a chip/identifier → the system sends a contact request → the owner decides how to respond.
- 🏥 **Partner-based verification:**  
  Clinics and pet shops confirm chip scans and assign a **trusted status** to reports.
- 🕒 **Event timeline:**  
  Every step (lost report, found report, scan confirmation, pickup agreement) is stored as an auditable event.

---

## 4. 🛠️ Technologies
- ⚙️ **Backend:** Rust (Axum or Actix-web), Tokio async runtime  
- 🗄️ **Databases:** PostgreSQL (per service), Redis (optional caching & rate limiting)  
- 🔄 **Communication:** REST (initial), async messaging (NATS / RabbitMQ) — thesis extension  
- 🎨 **Frontend:** Angular (TypeScript)  
- 🔐 **Authentication:** JWT + RBAC (role-based access control)  
- ➕ **Extra features:** QR codes, maps & geolocation, image uploads  
- 📦 **Deployment:** Docker / docker-compose (optional, +10 points)

---

## 5. 🧱 System Architecture (Microservices)
The system follows a **microservice architecture** with at least **4 independent services**, each owning its own database.

### 5.1 🔐 Auth Service
**Responsibilities:**
- user registration & login
- JWT token issuance and validation
- RBAC (OWNER, FINDER, PARTNER, WALKER, ADMIN)

**Data:**  
`users`, `roles`, `verification_requests`

---

### 5.2 🐕 Pet Registry Service
**Responsibilities:**
- CRUD operations for pets (profile, photos, distinguishing marks)
- microchip storage & privacy settings
- pet ownership management

**Data:**  
`pets`, `chips`, `ownership`, `privacy_settings`

---

### 5.3 🚨 Lost & Found (Cases) Service
**Responsibilities:**
- creation of lost cases & found reports
- **claim flow** (finder → owner contact request)
- case status tracking & event timeline

**Data:**  
`cases`, `reports`, `case_events`

---

### 5.4 🏥 Partners Service (Vet Clinics / Pet Shops)
**Responsibilities:**
- partner profile & location management
- chip scan confirmation (*trusted scan*)
- linking scans to cases

**Data:**  
`partners`, `partner_locations`, `scan_confirmations`

---

### 5.5 🚶‍♂️ (Bachelor Thesis Extension) Walks & Community Service
**Responsibilities:**
- volunteer search & walking requests
- reputation and rating system

**Data:**  
`search_tasks`, `walk_jobs`, `ratings`

---

## 6. 📋 Functional Requirements (Use Cases)

### 👤 Owner (OWNER)
- register account & create pet profile
- activate **Lost Mode**
- manage found reports
- approve / reject contact requests

### 🔍 Finder (FINDER)
- report found pet (📍 location + 📷 photo)
- submit chip/identifier
- track request status (pending / approved / declined)

### 🏥 Partner (PARTNER)
- manage partner profile & locations
- confirm chip scans
- optionally add non-medical notes

### 🛡️ Administrator (ADMIN)
- moderate reports
- resolve disputes
- manage partner verification

---

## 7. ⚖️ Non-Functional Requirements
- 🔐 Security: argon2 password hashing, JWT, rate limiting
- 🕵️ Privacy: owner contact details are never publicly visible
- 📜 Audit trail: persistent event timelines
- 📈 Scalability: ready for event-driven architecture

---

## 8. 🧮 Grading Criteria Mapping (NTP)
- ✅ Microservices (4+) + databases + CRUD + auth + communication → **60 points**
- ➕ At least 2 additional features → **10 points**
  - QR code generation
  - Maps & geolocation
  - (optional) Image uploads
- 🚀 At least 1 advanced feature → **10 points**
  - Dockerized services
  - or async messaging (NATS / RabbitMQ)

---

## 9. 🗺️ Implementation Plan

### 🧪 MVP (Project Phase)
- Auth + Registry + Cases + Partners
- Lost/found workflow + trusted scan
- Angular frontend
- QR codes + map support

### 🎓 Bachelor Thesis Extension
- Community & walks service
- Event-driven architecture
- Performance & analytics dashboards
- Optional Python ML module for report matching

---

## 10. ▶️ Local Setup
- Each service uses its own `.env` file
- Optional `docker-compose` for local deployment
- Angular frontend communicates with APIs directly or via gateway

---

