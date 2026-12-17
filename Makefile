# Omniflow - jalankan `make` untuk melihat daftar perintah.

export PATH := $(HOME)/.cargo/bin:$(PATH)
SHELL := /bin/sh

# Path lengkap: make 3.81 (bawaan macOS) tidak memakai PATH di atas untuk
# perintah yang dijalankan tanpa shell.
CARGO ?= $(shell command -v cargo 2>/dev/null || echo $(HOME)/.cargo/bin/cargo)
RUSTUP ?= $(shell command -v rustup 2>/dev/null || echo $(HOME)/.cargo/bin/rustup)

APP := apps/omniflow
DIOXUS_VERSION := 0.7.10
PORT ?= 8080

# make build-android RELEASE=1 SERVER_URL=https://api.contoh.com
RELEASE ?=
SERVER_URL ?=
BUILD_FLAGS := $(if $(RELEASE),--release)
# Hanya diekspor bila diisi: nilai kosong membuat client native panic.
ifneq ($(strip $(SERVER_URL)),)
export OMNIFLOW_SERVER_URL := $(SERVER_URL)
endif

ifeq ($(shell uname -s),Darwin)
ANDROID_HOME ?= $(HOME)/Library/Android/sdk
else
ANDROID_HOME ?= $(HOME)/Android/Sdk
endif
ANDROID_NDK_HOME ?= $(shell ls -d "$(ANDROID_HOME)"/ndk/* 2>/dev/null | sort -V | tail -1)
export ANDROID_HOME
export ANDROID_NDK_HOME

TEST_CRATES := -p identity-domain -p identity-application \
	-p workflow-domain -p workflow-application

.DEFAULT_GOAL := help
.PHONY: help setup setup-mobile env db-up db-down db-logs db-shell \
	web desktop ios android adb-reverse \
	build-web build-desktop build-ios build-android \
	test check lint fmt fmt-check ci clean

help: ## Tampilkan daftar perintah
	@awk 'BEGIN {FS = ":.*## "} /^##@/ {printf "\n%s\n", substr($$0, 5)} \
		/^[a-z][a-z-]*:.*## / {printf "  %-15s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

##@ Persiapan
setup: ## Pasang target wasm dan dioxus-cli (butuh rustup)
	$(RUSTUP) target add wasm32-unknown-unknown
	$(CARGO) install dioxus-cli --version $(DIOXUS_VERSION) --locked

setup-mobile: ## Pasang target Rust untuk Android dan iOS simulator
	$(RUSTUP) target add aarch64-linux-android aarch64-apple-ios-sim

env: ## Buat .env dari contoh (tidak menimpa yang sudah ada)
	@test -f .env && echo ".env sudah ada" || { cp .env.example .env && echo ".env dibuat"; }

##@ Database
db-up: ## Nyalakan PostgreSQL
	docker compose up -d --wait

db-down: ## Matikan PostgreSQL (data tetap tersimpan)
	docker compose down

db-logs: ## Ikuti log PostgreSQL
	docker compose logs -f postgres

db-shell: ## Buka psql
	docker compose exec postgres psql -U omniflow

##@ Development (hot reload)
web: ## Web + server di http://127.0.0.1:8080 (ubah dengan PORT=)
	cd $(APP) && dx serve --platform web --port $(PORT)

desktop: ## Aplikasi desktop + server
	cd $(APP) && dx serve --platform desktop

ios: ## iOS simulator + server (hanya macOS)
	cd $(APP) && dx serve --platform ios

android: ## Emulator/perangkat Android + server
	cd $(APP) && dx serve --platform android

adb-reverse: ## Teruskan port server ke perangkat Android
	"$(ANDROID_HOME)/platform-tools/adb" reverse tcp:$(PORT) tcp:$(PORT)

##@ Build (tambahkan RELEASE=1 untuk rilis)
build-web: ## Build web + server
	cd $(APP) && dx build --platform web $(BUILD_FLAGS)

build-desktop: ## Build untuk OS yang sedang dipakai
	cd $(APP) && dx build --platform desktop $(BUILD_FLAGS)

build-ios: ## Build iOS (hanya macOS)
	cd $(APP) && dx build --platform ios $(BUILD_FLAGS)

build-android: ## Build Android
	cd $(APP) && dx build --platform android $(BUILD_FLAGS)

##@ Kualitas kode
test: ## Tes domain dan use case (tanpa database)
	$(CARGO) test $(TEST_CRATES)

check: ## Type-check server, web, dan desktop
	$(CARGO) check -p omniflow --features server
	$(CARGO) check -p omniflow --features web --target wasm32-unknown-unknown
	$(CARGO) check -p omniflow --features desktop

lint: ## Clippy pada kode server
	$(CARGO) clippy -p omniflow --features server --all-targets

fmt: ## Format kode
	$(CARGO) fmt --all

fmt-check: ## Cek format tanpa mengubah file
	$(CARGO) fmt --all -- --check

ci: fmt-check lint test check ## Semua pemeriksaan sekaligus

clean: ## Hapus hasil build
	$(CARGO) clean
