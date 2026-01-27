import 'dart:ffi';
import 'dart:convert';
import 'package:ffi/ffi.dart';

/**
 * مثال تكامل Flutter مع المحرك عبر dart:ffi
 * Flutter integration example via dart:ffi
 */

typedef EventCallback = Void Function(Int32 type, Pointer<Utf8> data);

class RewardedAdsEngine {
  late DynamicLibrary _lib;

  // تعريف الدوال
  late int Function(Pointer<Utf8>) _init;
  late void Function(Pointer<NativeFunction<EventCallback>>) _setCallback;
  late bool Function() _canShow;

  RewardedAdsEngine() {
    _lib = DynamicLibrary.open('librewarded_ads_engine.so');
    _init = _lib.lookupFunction<Int32 Function(Pointer<Utf8>), int Function(Pointer<Utf8>)>('rewarded_ads_init');
    _setCallback = _lib.lookupFunction<Void Function(Pointer<NativeFunction<EventCallback>>), void Function(Pointer<NativeFunction<EventCallback>>)>('rewarded_ads_set_event_callback');
    _canShow = _lib.lookupFunction<Uint8 Function(), bool Function()>('rewarded_ads_can_show');
  }

  void initialize() {
    final config = '{"mode": "test"}'.toNativeUtf8();
    _init(config);
    malloc.free(config);

    // تعيين الكولباك
    final callback = Pointer.fromFunction<EventCallback>(_onEvent);
    _setCallback(callback);
  }

  static void _onEvent(int type, Pointer<Utf8> dataPtr) {
    final data = dataPtr.toDartString();
    print('Flutter Event: $type, Data: $data');

    if (type == 4) { // RewardGranted
      print('Giving coins to player!');
    }
  }

  bool get canShow => _canShow();
}

void main() {
  final engine = RewardedAdsEngine();
  engine.initialize();

  if (engine.canShow) {
    print('Ready to show ads');
  }
}
