IMAGE ?= isbd-mimuw-db:latest
DATA ?= $(CURDIR)/data

.PHONY: all build docker run

all: build

build:
	cargo build --release

docker:
	docker build -f Dockerfile -t $(IMAGE) ..

run:
	docker run --rm --init -p 8080:8080 -v $(DATA):/data:ro -v isbd-db:/db $(IMAGE)
