package com.example.rewardedads

/**
 * مثال تكامل Kotlin مع المحرك عبر JNI
 * Kotlin integration example with the engine via JNI
 */
class RewardedAdsManager {
    companion object {
        init {
            System.loadLibrary("rewarded_ads_engine")
        }
    }

    // دوال Native المقابلة لـ FFI
    private external fun nativeInit(configJson: String): Boolean
    private external fun nativeSetCallback(callback: (Int, String) -> Unit)
    private external fun nativeCanShow(): Boolean
    private external fun nativeSelect(): AdDecision?
    private external fun nativeOnStarted()
    private external fun nativeOnCompleted()

    fun initialize(config: String) {
        if (nativeInit(config)) {
            nativeSetCallback { type, data ->
                when (type) {
                    1 -> println("Loaded")
                    2 -> println("Started")
                    3 -> println("Completed")
                    4 -> {
                        println("Reward Granted!")
                        grantUserReward()
                    }
                    5 -> println("Failed: $data")
                }
            }
        }
    }

    fun showAdIfAvailable() {
        if (nativeCanShow()) {
            val decision = nativeSelect()
            if (decision != null) {
                println("Showing ad from ${decision.providerId}")
                // هنا يتم استدعاء SDK الإعلانات الحقيقي (AdMob etc)
                // nativeOnStarted()
                // ... بعد انتهاء الفيديو:
                // nativeOnCompleted()
            }
        }
    }

    private fun grantUserReward() {
        // تنفيذ منح المكافأة في التطبيق
    }
}

data class AdDecision(
    val adId: String,
    val providerId: String,
    val ecpm: Float
)
