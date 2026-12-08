import 'dart:convert';
import 'dart:ffi';
import 'dart:io';

import 'package:ffi/ffi.dart';

typedef _VersionNative = Pointer<Utf8> Function();
typedef _VersionDart = Pointer<Utf8> Function();
typedef _FreeNative = Void Function(Pointer<Utf8>);
typedef _FreeDart = void Function(Pointer<Utf8>);
typedef _ParseNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _ParseDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _MatchNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, Bool);
typedef _MatchDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, bool);
typedef _ShoppingNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>);
typedef _ShoppingDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>);
typedef _ExpiryNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _ExpiryDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _ShoppingListNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _ShoppingListDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);

class RustBridge {
  RustBridge._();

  static final RustBridge instance = RustBridge._();

  late final DynamicLibrary _lib = _open();
  late final _VersionDart _version = _lib.lookupFunction<_VersionNative, _VersionDart>('leftovr_core_version');
  late final _FreeDart _free = _lib.lookupFunction<_FreeNative, _FreeDart>('leftovr_free_string');
  late final _ParseDart _parse = _lib.lookupFunction<_ParseNative, _ParseDart>('leftovr_parse_quick_entry');
  late final _MatchDart _match = _lib.lookupFunction<_MatchNative, _MatchDart>('leftovr_match_recipes');
  late final _ShoppingDart _shopping = _lib.lookupFunction<_ShoppingNative, _ShoppingDart>('leftovr_shopping_markdown');
  late final _ExpiryDart _expiry = _lib.lookupFunction<_ExpiryNative, _ExpiryDart>('leftovr_expiry_report');
  late final _ShoppingListDart _shoppingList = _lib.lookupFunction<_ShoppingListNative, _ShoppingListDart>('leftovr_shopping_list');

  DynamicLibrary _open() {
    final exeDir = File(Platform.resolvedExecutable).parent.path;
    final fileName = Platform.isWindows
        ? 'leftovr_core.dll'
        : Platform.isMacOS
            ? 'libleftovr_core.dylib'
            : 'libleftovr_core.so';
    final candidates = <String>[
      '$exeDir/lib/$fileName',
      '$exeDir/$fileName',
      '$exeDir/../lib/$fileName',
      '${Directory.current.path}/rust_core/target/release/$fileName',
      '${Directory.current.path}/rust_core/target/debug/$fileName',
      '${Directory.current.path}/../rust_core/target/debug/$fileName',
      '${Directory.current.path}/rust_core/target/release/libleftovr_core.so',
      '${Directory.current.path}/rust_core/target/debug/libleftovr_core.so',
      fileName,
    ];
    for (final path in candidates) {
      if (File(path).existsSync() || !path.contains(Platform.pathSeparator)) {
        try {
          return DynamicLibrary.open(path);
        } catch (_) {
          // try next
        }
      }
    }
    throw StateError(
      'Could not load $fileName. Build it with: (cd rust_core && cargo build --release)',
    );
  }

  String _takeString(Pointer<Utf8> ptr) {
    if (ptr == nullptr) return 'null';
    final value = ptr.toDartString();
    _free(ptr);
    return value;
  }

  String version() => _takeString(_version());

  Map<String, dynamic>? parseQuickEntry(String input, DateTime today) {
    final inputPtr = input.toNativeUtf8();
    final todayPtr = _date(today).toNativeUtf8();
    try {
      final raw = _takeString(_parse(inputPtr, todayPtr));
      if (raw == 'null' || raw.isEmpty) return null;
      final decoded = jsonDecode(raw);
      if (decoded is! Map<String, dynamic>) return null;
      return decoded;
    } finally {
      malloc.free(inputPtr);
      malloc.free(todayPtr);
    }
  }

  List<Map<String, dynamic>> matchRecipes(List<Map<String, dynamic>> items, String query, bool readyOnly) {
    final itemsPtr = jsonEncode(items).toNativeUtf8();
    final queryPtr = query.toNativeUtf8();
    try {
      final raw = _takeString(_match(itemsPtr, queryPtr, readyOnly));
      final decoded = jsonDecode(raw);
      if (decoded is! List) return const [];
      return decoded.whereType<Map<String, dynamic>>().toList();
    } finally {
      malloc.free(itemsPtr);
      malloc.free(queryPtr);
    }
  }

  String shoppingMarkdown(List<Map<String, dynamic>> plan, List<Map<String, dynamic>> stock, DateTime today) {
    final planPtr = jsonEncode(plan).toNativeUtf8();
    final stockPtr = jsonEncode(stock).toNativeUtf8();
    final todayPtr = _date(today).toNativeUtf8();
    try {
      return _takeString(_shopping(planPtr, stockPtr, todayPtr));
    } finally {
      malloc.free(planPtr);
      malloc.free(stockPtr);
      malloc.free(todayPtr);
    }
  }

  String expiryReport(List<Map<String, dynamic>> items, DateTime today) {
    final itemsPtr = jsonEncode(items).toNativeUtf8();
    final todayPtr = _date(today).toNativeUtf8();
    try {
      return _takeString(_expiry(itemsPtr, todayPtr));
    } finally {
      malloc.free(itemsPtr);
      malloc.free(todayPtr);
    }
  }

  List<Map<String, dynamic>> shoppingList(List<Map<String, dynamic>> plan, List<Map<String, dynamic>> stock) {
    final planPtr = jsonEncode(plan).toNativeUtf8();
    final stockPtr = jsonEncode(stock).toNativeUtf8();
    try {
      final raw = _takeString(_shoppingList(planPtr, stockPtr));
      final decoded = jsonDecode(raw);
      if (decoded is! List) return const [];
      return decoded.whereType<Map<String, dynamic>>().toList();
    } finally {
      malloc.free(planPtr);
      malloc.free(stockPtr);
    }
  }

  static String _date(DateTime d) =>
      '${d.year.toString().padLeft(4, '0')}-${d.month.toString().padLeft(2, '0')}-${d.day.toString().padLeft(2, '0')}';
}
