/**
 * Rewarded Ads Engine - C Interface Header
 * Version: 1.0.0
 * License: Commercial
 */

#ifndef REWARDED_ADS_ENGINE_H
#define REWARDED_ADS_ENGINE_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Initialize the engine with default settings.
 * Returns 0 on success, -1 on failure.
 */
int rewarded_ads_init_minimal(void);

/**
 * Set the event callback function.
 * callback: A pointer to a function that receives a JSON string representing the event.
 */
typedef void (*FfiEventCallback)(const char* event_json);
void rewarded_ads_set_callback(FfiEventCallback callback);

/**
 * Check if an ad can be shown for the given mode.
 * mode: 0 for Mandatory (Banner), 1 for Optional (Rewarded).
 */
bool rewarded_ads_can_show(int mode);

/**
 * Request ad selection for the given mode.
 * Returns 0 if an ad was successfully selected and loaded, -1 otherwise.
 */
int rewarded_ads_select_with_mode(int mode);

/**
 * Convenience function for selecting an Optional (Rewarded) ad.
 */
int rewarded_ads_select(void);

/**
 * Get the state of the engine as a JSON string.
 * Note: Returned string must be freed using rewarded_ads_free_string.
 */
char* rewarded_ads_get_state(void);

/**
 * Get the result data of the last loaded ad as a JSON string.
 * Note: Returned string must be freed using rewarded_ads_free_string.
 */
char* rewarded_ads_get_last_result(void);

/**
 * Free a string allocated by the engine.
 */
void rewarded_ads_free_string(char* s);

/**
 * Notify the engine that an ad has started playing.
 */
int rewarded_ads_on_started(void);

/**
 * Notify the engine that an ad playback has completed.
 * Triggers suppression policy if it was an Optional ad.
 */
int rewarded_ads_on_completed(void);

/**
 * Notify the engine that an ad has failed to play.
 * code: Error code (1: No Ad, 2: Limit Reached, 5: Provider Error).
 */
void rewarded_ads_on_failed(int code);

/**
 * Check if ads are currently suppressed.
 */
bool rewarded_ads_is_suppressed(void);

/**
 * Get the count of rewarded ads watched today.
 */
int rewarded_ads_daily_rewarded_count(void);

/**
 * Get the remaining seconds of suppression.
 */
int rewarded_ads_suppression_remaining_seconds(void);

#ifdef __cplusplus
}
#endif

#endif // REWARDED_ADS_ENGINE_H
