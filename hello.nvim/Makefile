UNAME := $(shell uname -s)

ifeq ($(UNAME),Darwin)
	LIB_EXT := dylib
else
	LIB_EXT := so
endif

.PHONY: build clean test-nvim

build:
	cargo build --release
	cp target/release/libhello_rust.$(LIB_EXT) lua/hello_rust.so

clean:
	cargo clean
	rm -f lua/hello_rust.so

test-nvim: build
	nvim -c "set rtp+=$(CURDIR)" -c "lua local hello = require('hello_rust'); hello.setup({ name = 'Kaz' }); hello.greet()"
