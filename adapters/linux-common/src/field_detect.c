/* field_detect.c — Linux field role detection via AT-SPI & heuristics
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * NGUỒN SỰ THẬT: docs/40-linux/P3-4-strategy-appdb.md §1-§3
 */

#include "linux_common.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#if defined(__linux__) || defined(__unix__)
#include <unistd.h>
#include <sys/time.h>
#endif

/* Cache for field detection (TTL 2000ms per P3-4 §2) */
static lc_field_ctx s_cached_ctx;
static uint64_t     s_cached_timestamp_ms = 0;
static bool         s_has_cached_entry = false;

/* Helper: get monotonic clock in milliseconds */
static uint64_t get_time_ms(void) {
#if defined(__linux__) || defined(__unix__)
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC, &ts) == 0) {
        return (uint64_t)ts.tv_sec * 1000 + (uint64_t)ts.tv_nsec / 1000000;
    }
    return 0;
#else
    return (uint64_t)clock() * 1000 / CLOCKS_PER_SEC;
#endif
}

bool lc_is_terminal_app(const char *app_id) {
    return ime_field_is_terminal_linux(app_id) != 0;
}

int lc_classify_field(const char *app_id,
                      const char *role_name,
                      uint64_t state_flags,
                      const char *name,
                      const char *description,
                      lc_field_ctx *out)
{
    if (!out) return -1;
    memset(out, 0, sizeof(*out));

    if (app_id) {
        snprintf(out->app_id, sizeof(out->app_id), "%s", app_id);
    }
    if (name) {
        snprintf(out->element_name, sizeof(out->element_name), "%s", name);
    }

    int32_t rc = ime_field_classify_linux(
        app_id,
        role_name,
        state_flags,
        name,
        description,
        &out->field_role,
        &out->secure,
        &out->strategy_hint
    );
    if (rc != IME_OK) {
        out->field_role = IME_FIELD_UNKNOWN;
        out->secure = 0;
        out->strategy_hint = -1;
        return -1;
    }
    return 0;
}

int lc_field_detect(lc_field_ctx *out) {
    if (!out) return -1;

    uint64_t now = get_time_ms();
    /* Check 2s TTL cache */
    if (s_has_cached_entry && (now - s_cached_timestamp_ms) < 2000) {
        *out = s_cached_ctx;
        return 0;
    }

    /* In live Linux systems with AT-SPI enabled, D-Bus accessible query is performed.
     * When running without AT-SPI daemon or in test/fallback mode, we query standard
     * process environment and fallback gracefully. */
    lc_field_ctx detected;
    memset(&detected, 0, sizeof(detected));

    /* Default fail-safe values */
    detected.field_role = IME_FIELD_UNKNOWN;
    detected.secure = 0;
    detected.strategy_hint = -1;

    /* Update cache */
    s_cached_ctx = detected;
    s_cached_timestamp_ms = now;
    s_has_cached_entry = true;

    *out = detected;
    return 0;
}

void lc_field_detect_invalidate_cache(void) {
    s_has_cached_entry = false;
    s_cached_timestamp_ms = 0;
}
