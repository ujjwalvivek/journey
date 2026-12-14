SHELL := /bin/sh

PLATFORMS := windows/amd64 windows/arm64 linux/amd64 linux/arm64 darwin/amd64 darwin/arm64

.PHONY: run run-debug release release-dirty release-dry release-headless release-skip-ci version \
        build build-release build-version build-all clean

# the game, native
run:
	cargo run --release -p journey-game

run-debug:
	cargo run -p journey-game

# release pipeline (no persistent binary)
release:
	go -C tools/release run .

release-dirty:
	go -C tools/release run . --dirty

release-dry:
	go -C tools/release run . --dry-run

release-headless:
	go -C tools/release run . --headless

release-skip-ci:
	go -C tools/release run . --skip-ci

version:
	go -C tools/versioning run .

# build binaries for this machine into tools/builds/
build: build-release build-version

build-release:
	go -C tools/release build -o ../builds/release .

build-version:
	go -C tools/versioning build -o ../builds/version .

# cross-platform builds -> tools/builds/<os>-<arch>/
build-all:
	@for p in $(PLATFORMS); do \
		os=$${p%/*}; arch=$${p#*/}; ext=; [ $$os = windows ] && ext=.exe; \
		echo "$$os-$$arch"; \
		GOOS=$$os GOARCH=$$arch go -C tools/release    build -o ../builds/$$os-$$arch/release$$ext . || exit 1; \
		GOOS=$$os GOARCH=$$arch go -C tools/versioning build -o ../builds/$$os-$$arch/version$$ext . || exit 1; \
	done

clean:
	rm -rf tools/builds
