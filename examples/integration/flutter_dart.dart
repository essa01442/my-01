/**
 * مثال دمج محرك الإعلانات في Flutter باستخدام dart:ffi
 * Ad Engine Integration Example for Flutter (Dart)
 *
 * الإصدار: v1.0.0
 * الترخيص: خاص (Commercial)
 */

import 'dart:ffi';
import 'package:ffi/ffi.dart';

// تعريف أنواع الدوال
typedef InitFunc = Int32 Function();
typedef InitFuncDart = int Function();

typedef SelectFunc = Int32 Function(Int32 mode);
typedef SelectFuncDart = int Function(int mode);

typedef CanShowFunc = Uint8 Function(Int32 mode); // bool as 0/1
typedef CanShowFuncDart = int Function(int mode);

typedef FreeStringFunc = Void Function(Pointer<Utf8>);
typedef FreeStringFuncDart = void Function(Pointer<Utf8>);

typedef GetResultFunc = Pointer<Utf8> Function();
typedef GetResultFuncDart = Pointer<Utf8> Function();

class AdEngineWrapper {
  late DynamicLibrary _lib;
  late InitFuncDart _init;
  late SelectFuncDart _select;
  late CanShowFuncDart _canShow;
  late GetResultFuncDart _getResult;
  late FreeStringFuncDart _freeString;

  AdEngineWrapper() {
    // تحميل المكتبة بناءً على المنصة
    _lib = DynamicLibrary.open('librewarded_ads_engine.so');

    _init = _lib.lookupFunction<InitFunc, InitFuncDart>('rewarded_ads_init_minimal');
    _select = _lib.lookupFunction<SelectFunc, SelectFuncDart>('rewarded_ads_select_with_mode');
    _canShow = _lib.lookupFunction<CanShowFunc, CanShowFuncDart>('rewarded_ads_can_show');
    _getResult = _lib.lookupFunction<GetResultFunc, GetResultFuncDart>('rewarded_ads_get_last_result');
    _freeString = _lib.lookupFunction<FreeStringFunc, FreeStringFuncDart>('rewarded_ads_free_string');
  }

  void initialize() {
    _init();
  }

  bool canShowAd(int mode) {
    return _canShow(mode) != 0;
  }

  void requestAd(int mode) {
    if (canShowAd(mode)) {
      if (_select(mode) == 0) {
        final ptr = _getResult();
        final json = ptr.toDartString();
        print("Ad Data: $json");

        // تحرير الذاكرة
        _freeString(ptr);
      }
    }
  }
}
