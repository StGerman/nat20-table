// C API of the iroh spike's static library (src/lib.rs). Every call blocks and returns JSON that
// the caller frees with spike_free.
#pragma once
#include <stdbool.h>
char *spike_connect(const char *endpoint_id, double watch_seconds, bool relay_only);
char *spike_ping(unsigned int n);
char *spike_fetch(const char *name);
char *spike_path(void);
void spike_close(void);
void spike_free(char *text);
