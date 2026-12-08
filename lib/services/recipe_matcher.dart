import '../models/fridge_item.dart';
import '../models/recipe.dart';
import 'rust_bridge.dart';

/// One recipe scored against what is currently in the fridge.
class RecipeMatch {
  const RecipeMatch({
    required this.recipe,
    required this.have,
    required this.missing,
    this.coverageOverride,
  });

  final Recipe recipe;
  final List<RecipeIngredient> have;
  final List<RecipeIngredient> missing;
  final double? coverageOverride;

  double get coverage => coverageOverride ?? (recipe.ingredients.isEmpty
      ? 0
      : have.length / recipe.ingredients.length);

  bool get ready => missing.isEmpty;

  String get coverageLabel => '${(coverage * 100).round()}%';
}

/// Scores the offline catalog against the inventory via the Rust core.
class RecipeMatcher {
  const RecipeMatcher();

  List<RecipeMatch> match(
    List<FridgeItem> items, {
    String query = '',
    bool readyOnly = false,
  }) {
    final itemsJson = items.map((i) => i.toJson()).toList();
    final rows = RustBridge.instance.matchRecipes(itemsJson, query, readyOnly);
    final matches = <RecipeMatch>[];
    for (final row in rows) {
      final id = row['id'] as String? ?? '';
      final recipe = Recipe.byId(id);
      if (recipe == null) continue;
      final have = _ingredients(row['have']);
      final missing = _ingredients(row['missing']);
      final coverage = (row['coverage'] as num?)?.toDouble();
      matches.add(RecipeMatch(
        recipe: recipe,
        have: have,
        missing: missing,
        coverageOverride: coverage,
      ));
    }
    return matches;
  }

  List<RecipeIngredient> _ingredients(dynamic value) {
    if (value is! List) return const [];
    return value.whereType<Map<String, dynamic>>().map((m) {
      return RecipeIngredient(
        m['name'] as String? ?? '',
        (m['quantity'] as num?)?.toInt() ?? 1,
        m['unit'] as String? ?? 'pcs',
      );
    }).toList();
  }
}
