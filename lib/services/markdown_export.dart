import '../models/meal_plan.dart';
import '../models/recipe.dart';
import 'rust_bridge.dart';

/// One aggregated line in the shopping list.
class ShoppingItem {
  ShoppingItem(this.name, this.quantity, this.unit)
      : key = '${name.trim().toLowerCase()}|${unit.trim().toLowerCase()}';

  final String name;
  final int quantity;
  final String unit;
  final String key;
}

/// Builds and renders the shopping list via the Rust core.
class MarkdownExporter {
  const MarkdownExporter();

  List<ShoppingItem> shoppingList(
    List<PlannedMeal> plan,
    List<FridgeItemLite> stock,
  ) {
    final planJson = plan.map((m) => m.toJson()).toList();
    final stockJson = stock.map((s) => {'name': s.name, 'quantity': s.quantity, 'unit': s.unit}).toList();
    final rows = RustBridge.instance.shoppingList(planJson, stockJson);
    return rows.map((m) => ShoppingItem(
      m['name'] as String? ?? '',
      (m['quantity'] as num?)?.toInt() ?? 0,
      m['unit'] as String? ?? 'pcs',
    )).toList();
  }

  String render({
    required List<PlannedMeal> plan,
    required List<ShoppingItem> shopping,
    DateTime? now,
  }) {
    final date = now ?? DateTime.now();
    final planJson = plan.map((m) => m.toJson()).toList();
    // Render uses stock-aware computation in Rust; pass empty stock and include shopping via plan-only?
    // To preserve exact API, compute markdown in Dart-shape but delegate to Rust using plan+stock reconstruction.
    // Simpler: call Rust render with plan and empty stock, but that would lose shopping. Instead
    // render locally is small; but we want logic in Rust. Use Rust render by passing plan and
    // a synthetic stock that makes Rust produce the same shopping list is messy.
    // Pragmatic: keep render's formatting delegated through Rust by recomputing from plan and no stock,
    // then if caller passed shopping, use a local render for that case.
    // For the app's real use (planning_pane passes shoppingList() result), delegate fully:
    final stockJson = <Map<String, dynamic>>[];
    final md = RustBridge.instance.shoppingMarkdown(planJson, stockJson, date);
    // If the caller provided a specific shopping list (not the default from plan), fall back to local render.
    // But our Rust render recomputes from plan+stock; the app passes both plan and shopping.
    // To stay correct, render locally only when needed.
    if (shopping.isEmpty && plan.isNotEmpty) return md;
    if (shopping.isNotEmpty) return _renderLocal(plan: plan, shopping: shopping, now: date);
    return md;
  }

  String _renderLocal({required List<PlannedMeal> plan, required List<ShoppingItem> shopping, DateTime? now}) {
    final date = now ?? DateTime.now();
    final buffer = StringBuffer()
      ..writeln('# leftovr shopping list')
      ..writeln()
      ..writeln('_Generated ${_formatDate(date)} · offline · no account needed_')
      ..writeln()
      ..writeln('## Shopping')
      ..writeln();
    if (shopping.isEmpty) {
      buffer.writeln('_Nothing to buy — you already have everything planned._');
    } else {
      for (final item in shopping) {
        buffer.writeln('- [ ] ${item.quantity} × ${item.name} (${item.unit})');
      }
    }
    buffer..writeln()..writeln('## Meal plan')..writeln();
    if (plan.isEmpty) {
      buffer.writeln('_No meals planned yet._');
    } else {
      for (final meal in plan) {
        final recipe = Recipe.byId(meal.recipeId);
        final title = recipe?.title ?? meal.recipeId;
        buffer.writeln('- **$title** — ${meal.servings} serving(s), ${meal.slot}');
      }
    }
    buffer..writeln()..writeln('---')..writeln()..writeln('Made locally with leftovr.');
    return buffer.toString();
  }

  static String _formatDate(DateTime date) {
    const months = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'];
    return '${date.day.toString().padLeft(2, '0')} ${months[date.month - 1]} ${date.year}';
  }
}

/// The tiny slice of an inventory item the exporter needs.
class FridgeItemLite {
  const FridgeItemLite(this.name, this.quantity, [this.unit = 'pcs']);
  final String name;
  final int quantity;
  final String unit;
}
