step "C batch calls: scalar bits, invalid rows and null arguments"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/batch.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/capi/batch
target/capi/batch
