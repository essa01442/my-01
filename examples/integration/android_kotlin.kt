/**
 * مثال دمج محرك الإعلانات في Android باستخدام Kotlin و JNA/JNI
 * Ad Engine Integration Example for Android (Kotlin)
 *
 * الإصدار: v1.0.0
 * الترخيص: خاص (Commercial)
 */

import android.content.Context
import android.util.Log

class AdEngineSDK(private val context: Context) {

    companion object {
        private const val TAG = "AdEngineSDK"

        // تحميل المكتبة (rewarded_ads_engine.so)
        init {
            System.loadLibrary("rewarded_ads_engine")
        }
    }

    // تعريف الواجهات الأصلية (Native APIs)
    private external fun rewarded_ads_init_minimal(): Int
    private external fun rewarded_ads_select_with_mode(mode: Int): Int
    private external fun rewarded_ads_get_last_result(): String?
    private external fun rewarded_ads_free_string(ptr: String) // ملاحظة: في JNI يتم التعامل مع السلاسل بشكل مختلف
    private external fun rewarded_ads_on_started(): Int
    private external fun rewarded_ads_on_completed(): Int
    private external fun rewarded_ads_on_failed(code: Int)
    private external fun rewarded_ads_can_show(mode: Int): Boolean

    /**
     * تهيئة المحرك عند تشغيل التطبيق
     */
    fun initialize() {
        val result = rewarded_ads_init_minimal()
        if (result == 0) {
            Log.i(TAG, "Ad Engine initialized successfully")
        } else {
            Log.e(TAG, "Failed to initialize Ad Engine")
        }
    }

    /**
     * طلب عرض إعلان مكافأة (Optional)
     */
    fun showRewardedVideo() {
        // 1. التحقق من إمكانية العرض (حالة الإخفاء أو الحدود اليومية)
        if (!rewarded_ads_can_show(1)) {
            Log.w(TAG, "Rewarded ad is suppressed or limit reached")
            return
        }

        // 2. طلب إعلان
        if (rewarded_ads_select_with_mode(1) == 0) {
            val adJson = rewarded_ads_get_last_result()
            Log.d(TAG, "Ad Selected: $adJson")

            // 3. إبلاغ المحرك ببدء العرض
            rewarded_ads_on_started()

            // 4. عرض الإعلان عبر SDK المنصة (AdMob مثلاً)
            // PlatformAds.show(adJson, onComplete = {
            //    rewarded_ads_on_completed()
            // }, onError = {
            //    rewarded_ads_on_failed(5)
            // })
        } else {
            Log.i(TAG, "No ad available at the moment")
        }
    }

    /**
     * طلب عرض بنر إجباري (Mandatory)
     */
    fun showMandatoryBanner() {
        if (rewarded_ads_can_show(0)) {
            if (rewarded_ads_select_with_mode(0) == 0) {
                val bannerJson = rewarded_ads_get_last_result()
                // عرض البنر في الواجهة...
                rewarded_ads_on_started()
            }
        }
    }
}
