import Foundation

/**
 * مثال تكامل Swift مع المحرك عبر C Interop
 * Swift integration example via C Interop
 */
class RewardedAdsExample {

    func setup() {
        // تهيئة المحرك
        let config = "{\"mode\": \"production\", \"max_daily_ads\": 3}"
        rewarded_ads_init(config)

        // تعيين الكولباك
        rewarded_ads_set_event_callback { eventType, dataPtr in
            let data = String(cString: dataPtr!)
            print("Event received: \(eventType), data: \(data)")

            if eventType == 4 { // RewardGranted
                print("Granting reward to user...")
            }
        }
    }

    func tryShowAd() {
        if rewarded_ads_can_show() {
            if let decision = rewarded_ads_select() {
                print("Ad selected: \(String(cString: decision.pointee.ad_id))")

                // عرض الإعلان باستخدام Google Mobile Ads أو أي SDK آخر
                // rewarded_ads_on_started()

                // تحرير الذاكرة
                rewarded_ads_free_decision(decision)
            }
        }
    }
}

// ملاحظة: هذه الدوال يجب أن تكون معرفة في Bridging Header أو modulemap
// @_sysv_abi for callback if needed on some platforms
