import '../models/fridge_item.dart';
import 'rust_bridge.dart';

/// The structured result of parsing one line of typed quick-entry text.
class QuickEntry {
  const QuickEntry({
    required this.name,
    required this.quantity,
    required this.unit,
    required this.category,
    required this.expiry,
    this.summaryText,
  });

  final String name;
  final int quantity;
  final String unit;
  final ItemCategory category;
  final DateTime expiry;
  final String? summaryText;

  FridgeItem toItem() => FridgeItem(
        name: name,
        category: category,
        quantity: quantity,
        unit: unit,
        expiry: expiry,
      );

  String get summary => summaryText ??
      '$quantity × $name · ${_title(category.label)} · ${_when(expiry)}';

  static String _title(String value) =>
      value.isEmpty ? value : value[0] + value.substring(1).toLowerCase();

  static String _when(DateTime date) {
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    final days = DateTime(date.year, date.month, date.day)
        .difference(today)
        .inDays;
    if (days < 0) return 'past date';
    if (days == 0) return 'use today';
    if (days == 1) return 'use tomorrow';
    return 'use in $days days';
  }
}

/// Parses short, natural lines via the Rust core (same behavior as before).
class QuickEntryParser {
  const QuickEntryParser();

  QuickEntry? parse(String raw) {
    final text = raw.trim();
    if (text.isEmpty) return null;
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    final map = RustBridge.instance.parseQuickEntry(text, today);
    if (map == null) return null;
    final categoryName = map['category'] as String? ?? 'other';
    return QuickEntry(
      name: map['name'] as String? ?? text,
      quantity: (map['quantity'] as num?)?.toInt() ?? 1,
      unit: map['unit'] as String? ?? 'pcs',
      category: ItemCategory.values.firstWhere(
        (c) => c.name == categoryName,
        orElse: () => ItemCategory.other,
      ),
      expiry: DateTime.tryParse(map['expiry'] as String? ?? '') ?? today.add(const Duration(days: 7)),
      summaryText: map['summary'] as String?,
    );
  }
}
