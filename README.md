# 📊 Data Marketplace Smart Contract (Soroban | Stellar)

## 🚀 Project Description

The **Data Marketplace Smart Contract** is a decentralized application built on the **Soroban smart contract platform** of the Stellar network.

This project enables data owners to **monetize datasets** by setting prices, while buyers can securely purchase access using blockchain-based authentication.

It showcases a **Web3 data economy**, where users retain ownership and control over their data without relying on centralized platforms.

<img width="1920" height="1020" alt="Screenshot 2026-04-13 135333" src="https://github.com/user-attachments/assets/7a6b72b5-09e5-4cc8-87c8-8c0e1f81ee87" />

---

## 🧠 What It Does

This smart contract allows:

* 👤 Data owners to list datasets and set prices
* 💰 Buyers to purchase dataset access
* 🔐 On-chain verification of access rights
* 📦 Secure storage of pricing and ownership

---

## ✨ Features

### 🔹 1. Data Ownership Control

* The first user who sets a price becomes the **owner**
* Only the owner can update dataset pricing

### 🔹 2. Flexible Pricing

* Each dataset can have a unique price
* Prevents invalid (zero or negative) pricing

### 🔹 3. Secure Purchase Mechanism

* Buyers must authenticate before purchase
* Prevents duplicate purchases

### 🔹 4. Access Control System

* Tracks which users have purchased access
* Public function to verify access

### 🔹 5. Safe Smart Contract Design

* Avoids unsafe `unwrap()` usage
* Includes validation and error handling

---

## 🛠️ Smart Contract Functions

### `set_data_price(owner, data_id, price)`

Sets or updates the price of a dataset.

* Requires owner authentication
* Assigns ownership on first use

---

### `get_data_price(data_id)`

Fetches the price of a dataset.

* Returns `0` if dataset does not exist

---

### `buy_data(buyer, data_id)`

Allows a user to purchase dataset access.

* Requires authentication
* Prevents duplicate purchases
* Grants access on success

> ⚠️ Note: Token payment logic can be added for real transactions

---

### `has_access(user, data_id)`

Checks if a user has access to a dataset.

* Returns `true` or `false`

---

## 🌐 Deployed Smart Contract

**Network:** Stellar Testnet

**Contract Address:**

```
CDHMPBKAU4NXX5GW7JAMU3ITU67ILCWFKC2CGZ7NPDU4YAQ6DM5U4SY4
```

**Explorer Link:**
https://stellar.expert/explorer/testnet/contract/CDHMPBKAU4NXX5GW7JAMU3ITU67ILCWFKC2CGZ7NPDU4YAQ6DM5U4SY4

---

## 🧩 Tech Stack

* **Language:** Rust (`#![no_std]`)
* **Framework:** Soroban SDK
* **Blockchain:** Stellar (Testnet)

---

## ⚠️ Limitations

* ❌ No token payment integration yet
* ❌ No metadata (e.g., IPFS hash for datasets)
* ❌ No time-limited access

---

## 🚀 Future Improvements

* 💰 Integrate token payments (Stellar assets / USDC)
* 🌐 Add IPFS-based data storage
* 🪙 NFT-based access control
* ⏳ Subscription or time-based access
* 📊 Dataset metadata support

---

## 📌 Use Cases

* Data monetization platforms
* Research data sharing
* API/data access marketplaces
* Web3 SaaS models

---

## 👨‍💻 Author

Built as a **Soroban smart contract project** for learning and real-world Web3 application development.

---

## 📜 License

This project is open-source and available under the MIT License.
