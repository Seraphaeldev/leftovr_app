import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'package:leftovr/cubit/fridge_cubit.dart';
import 'package:leftovr/main.dart';
import 'package:leftovr/models/fridge_item.dart';
import 'package:leftovr/models/meal_plan.dart';
import 'package:leftovr/screens/home_screen.dart';
import 'package:leftovr/screens/splash_screen.dart';
import 'package:leftovr/services/expiry.dart';
import 'package:leftovr/services/markdown_export.dart';
import 'package:leftovr/services/quick_entry.dart';
import 'package:leftovr/widgets/decorations.dart';

Future<void> _openApp(WidgetTester tester) async {
  SharedPreferences.setMockInitialValues({});
  final prefs = await SharedPreferences.getInstance();
  await tester.pumpWidget(LeftovrApp(prefs: prefs));
  await tester.tapAt(const Offset(20, 20)); // skip the splash
  await tester.pumpAndSettle();
  expect(find.byType(HomeScreen), findsOneWidget);
}

/// Scrolls a widget into view before tapping — the item list is scrollable.
Future<void> _tap(WidgetTester tester, Finder finder) async {
  await tester.ensureVisible(finder);
  await tester.pumpAndSettle();
  await tester.tap(finder);
  await tester.pumpAndSettle();
}

Finder _nameField() => find.byWidgetPredicate(
      (w) => w is TextField && w.decoration?.hintText == 'e.g. Greek yogurt',
    );

Finder _searchField() => find.byWidgetPredicate(
      (w) => w is TextField && w.decoration?.hintText == 'Search',
    );

Finder _quickField() => find.byWidgetPredicate(
      (w) =>
          w is TextField &&
          (w.decoration?.hintText ?? '').startsWith('Quick add'),
    );

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('splash materialises the dot-matrix name on white',
      (tester) async {
    SharedPreferences.setMockInitialValues({});
    final prefs = await SharedPreferences.getInstance();
    await tester.pumpWidget(LeftovrApp(prefs: prefs));

    // The dot grid is present from the first frame.
    expect(find.byType(DotMatrixText), findsOneWidget);
    expect(find.text('leftovr'), findsNothing); // no plain text — drawn as dots

    // Let the scan wave form the word; it stays a painted grid throughout.
    await tester.pump(const Duration(milliseconds: 2400));
    expect(find.byType(DotMatrixText), findsOneWidget);

    await tester.tapAt(const Offset(20, 20));
    await tester.pumpAndSettle();
    expect(find.byType(HomeScreen), findsOneWidget);
  });

  testWidgets('splash fades in as the animation advances', (tester) async {
    SharedPreferences.setMockInitialValues({});
    final prefs = await SharedPreferences.getInstance();
    await tester.pumpWidget(LeftovrApp(prefs: prefs));

    Opacity splashOpacity() => tester.widget<Opacity>(
          find
              .descendant(
                of: find.byType(SplashScreen),
                matching: find.byType(Opacity),
              )
              .first,
        );

    // At t = 0 the matrix is invisible; the controller's ticks must rebuild
    // the splash or it stays a blank white screen for the whole 3.2 seconds.
    expect(splashOpacity().opacity, lessThan(0.1));

    await tester.pump(const Duration(milliseconds: 800)); // t = 0.25
    expect(splashOpacity().opacity, greaterThan(0.9));

    await tester.pump(const Duration(milliseconds: 2200)); // t = 0.9375
    expect(splashOpacity().opacity, lessThan(1.0)); // easing out
  });

  testWidgets('expired items are removed automatically when the app opens',
      (tester) async {
    await _openApp(tester);

    // The seed contains an item dated yesterday; it must not stay in the list.
    expect(find.text('Chicken breast'), findsNothing);
    // An item expiring today is still usable and stays put.
    expect(find.text('Leftover pasta'), findsOneWidget);
  });

  testWidgets('home shows the inventory with images and controls',
      (tester) async {
    await _openApp(tester);

    expect(find.text('TOTAL ITEMS'), findsOneWidget);
    expect(find.text('Items'), findsOneWidget);
    expect(find.text('Milk'), findsOneWidget);
    expect(find.byType(Image), findsWidgets);
    expect(find.text('Add item'), findsWidgets);
  });

  testWidgets('notification button opens the expiry alerts panel',
      (tester) async {
    await _openApp(tester);

    await _tap(tester, find.byTooltip('Notifications'));

    expect(find.text('Expiry alerts'), findsOneWidget);
    expect(find.text('Leftover pasta'), findsWidgets);
  });

  testWidgets('notification panel closes on an outside tap and opens again',
      (tester) async {
    await _openApp(tester);

    await _tap(tester, find.byTooltip('Notifications'));
    expect(find.text('Expiry alerts'), findsOneWidget);

    // A tap outside the popup should dismiss it, and the button must still be
    // usable afterwards instead of staying stuck as "open".
    await tester.tapAt(const Offset(10, 10));
    await tester.pumpAndSettle();
    expect(find.text('Expiry alerts'), findsNothing);

    await _tap(tester, find.byTooltip('Notifications'));
    expect(find.text('Expiry alerts'), findsOneWidget);
  });

  testWidgets('typing in search filters without leaving the page',
      (tester) async {
    await _openApp(tester);

    await tester.enterText(_searchField(), 'milk');
    await tester.pumpAndSettle();

    expect(find.text('Milk'), findsOneWidget);
    expect(find.text('Eggs'), findsNothing);
    expect(find.byType(HomeScreen), findsOneWidget);
  });

  testWidgets('a category chip filters the list', (tester) async {
    await _openApp(tester);

    await _tap(tester, find.text('Dairy').first);

    expect(find.text('Milk'), findsOneWidget);
    expect(find.text('Spinach'), findsNothing);
  });

  testWidgets('adding an item shows it immediately', (tester) async {
    await _openApp(tester);

    await _tap(tester, find.text('Add item').first);
    await tester.enterText(_nameField(), 'Test yogurt');
    await _tap(
      tester,
      find.descendant(
        of: find.byType(Dialog),
        matching: find.text('Add item'),
      ),
    );

    expect(find.text('Test yogurt'), findsOneWidget);
  });

  testWidgets('quantity stepper updates the item in place', (tester) async {
    await _openApp(tester);

    final milkRow = find
        .ancestor(of: find.text('Milk'), matching: find.byType(RepaintBoundary))
        .first;
    expect(
      find.descendant(of: milkRow, matching: find.text('1')),
      findsOneWidget,
    );

    await _tap(
      tester,
      find.descendant(of: milkRow, matching: find.byIcon(Icons.add)).first,
    );

    expect(
      find.descendant(of: milkRow, matching: find.text('2')),
      findsOneWidget,
    );
    expect(find.text('Milk'), findsOneWidget);
  });

  testWidgets('removing an item takes it off the screen', (tester) async {
    await _openApp(tester);

    final milkRow = find
        .ancestor(of: find.text('Milk'), matching: find.byType(RepaintBoundary))
        .first;
    await _tap(
      tester,
      find.descendant(of: milkRow, matching: find.byIcon(Icons.close)).first,
    );

    expect(find.text('Milk'), findsNothing);
  });

  Color background(WidgetTester tester) =>
      tester.widget<Scaffold>(find.byType(Scaffold).first).backgroundColor!;

  Color cardFill(WidgetTester tester) {
    final box = tester.widget<DecoratedBox>(find.byKey(const ValueKey('inventory-card')));
    return (box.decoration as BoxDecoration).color!;
  }

  testWidgets('theme toggle repaints the entire app, not just the toggle',
      (tester) async {
    await _openApp(tester);

    // Light by default — the real page and card colours are light.
    expect(find.byTooltip('Switch to dark'), findsOneWidget);
    final light = background(tester);
    final lightCard = cardFill(tester);
    expect(light, isNot(const Color(0xFF000000)));

    await _tap(tester, find.byTooltip('Switch to dark'));
    expect(find.byTooltip('Switch to light'), findsOneWidget);
    final dark = background(tester);
    expect(dark, const Color(0xFF000000));
    expect(dark, isNot(light));

    // Cards switch too — this is the bug the old implementation missed.
    final darkCard = cardFill(tester);
    expect(darkCard, isNot(lightCard));
    expect(darkCard, const Color(0xFF1C1C1E));

    await _tap(tester, find.byTooltip('Switch to light'));
    expect(find.byTooltip('Switch to dark'), findsOneWidget);
    expect(background(tester), light);
    expect(cardFill(tester), lightCard);
  });

  testWidgets('sorting the list works', (tester) async {
    await _openApp(tester);

    await _tap(tester, find.text('Sort'));
    await _tap(tester, find.text('By name'));

    expect(find.text('Bananas'), findsOneWidget);
    expect(find.text('Butter'), findsOneWidget);
  });

  testWidgets('keyboard quick entry parses and adds an item', (tester) async {
    await _openApp(tester);

    await tester.enterText(_quickField(), '3 yogurt 2d');
    await tester.pumpAndSettle();
    expect(
      find.text('3 × Yogurt · Dairy · use in 2 days'),
      findsOneWidget,
    );

    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    expect(find.text('Yogurt'), findsOneWidget);
  });

  testWidgets('offline recipe matcher can plan a meal', (tester) async {
    await _openApp(tester);

    expect(find.text('PLAN & COOK'), findsOneWidget);
    expect(find.text('Cook this'), findsWidgets);

    await _tap(tester, find.text('Cook this').first);
    await _tap(tester, find.text('Plan'));

    expect(find.textContaining('servings · Dinner'), findsOneWidget);
  });

  testWidgets('shopping list exports Markdown with missing ingredients',
      (tester) async {
    await _openApp(tester);

    final card = find
        .ancestor(
          of: find.text('Simple Chicken & Rice'),
          matching: find.byType(AppCard),
        )
        .first;
    await _tap(
      tester,
      find.descendant(of: card, matching: find.text('Cook this')),
    );

    await _tap(tester, find.text('List'));
    expect(find.text('MARKDOWN PREVIEW'), findsOneWidget);

    await _tap(tester, find.text('Export Markdown'));
    expect(
      find.textContaining('# leftovr shopping list'),
      findsNWidgets(2), // preview + export dialog
    );
    expect(find.textContaining('rice'), findsWidgets);
  });

  test('shopping list shares one stock balance across planned meals', () {
    final shopping = const MarkdownExporter().shoppingList(
      [
        PlannedMeal(recipeId: 'tomato_omelette', servings: 1),
        PlannedMeal(recipeId: 'tomato_omelette', servings: 1),
      ],
      const [FridgeItemLite('eggs', 3)],
    );

    final eggs = shopping.singleWhere((i) => i.name.toLowerCase() == 'eggs');
    expect(eggs.quantity, 3); // 6 needed across two meals, 3 in stock
  });

  test('shopping list ignores stock in an incompatible unit', () {
    final shopping = const MarkdownExporter().shoppingList(
      [PlannedMeal(recipeId: 'spinach_pasta', servings: 2)],
      const [FridgeItemLite('milk', 1, 'L')],
    );

    final milk = shopping.singleWhere((i) => i.name.toLowerCase() == 'milk');
    expect(milk.unit, 'cup');
    expect(milk.quantity, 1); // 1 L cannot cover 1 cup
  });

  test('shopping list accepts matching plural units', () {
    final shopping = const MarkdownExporter().shoppingList(
      [PlannedMeal(recipeId: 'chicken_rice', servings: 2)],
      const [FridgeItemLite('rice', 1, 'cups')],
    );

    expect(shopping.where((i) => i.name.toLowerCase() == 'rice'), isEmpty);
  });

  test('quick entry parser understands quantity, expiry and category', () {
    final parsed = const QuickEntryParser().parse('2 milk 3d')!;
    expect(parsed.name, 'Milk');
    expect(parsed.quantity, 2);
    expect(parsed.category, ItemCategory.dairy);

    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    expect(
      parsed.expiry.difference(today).inDays,
      3,
    );
    expect(const QuickEntryParser().parse('   '), isNull);
  });

  test('expiry is compared by calendar day, not elapsed hours', () {
    final item = FridgeItem(
      name: 'Yogurt',
      category: ItemCategory.dairy,
      expiry: DateTime(2026, 3, 8),
    );

    expect(item.isExpiredAt(DateTime(2026, 3, 8, 23, 59)), isFalse);
    expect(item.isExpiredAt(DateTime(2026, 3, 9, 0, 1)), isTrue);
  });

  test('loading removes items whose expiry date has passed', () async {
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    SharedPreferences.setMockInitialValues({
      'fridge_items_v1': FridgeItem.encodeList([
        FridgeItem(
          id: 'expired',
          name: 'Old milk',
          category: ItemCategory.dairy,
          expiry: today.subtract(const Duration(days: 1)),
        ),
        FridgeItem(
          id: 'fresh',
          name: 'New milk',
          category: ItemCategory.dairy,
          expiry: today.add(const Duration(days: 2)),
        ),
      ]),
      'expiry_notified_v1': ExpiryMonitor({'expired', 'fresh'}).encode(),
    });
    final prefs = await SharedPreferences.getInstance();
    final cubit = FridgeCubit(prefs);

    await cubit.load();

    expect(cubit.state.items.map((item) => item.id), ['fresh']);
    // Stale notification bookkeeping is dropped along with the item.
    expect(cubit.notifiedIds, isNot(contains('expired')));
    expect(cubit.notifiedIds, contains('fresh'));
    expect(prefs.getString('fridge_items_v1'), isNot(contains('Old milk')));
  });

  test('loading keeps a fresh item that shares an expired id', () async {
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    SharedPreferences.setMockInitialValues({
      'fridge_items_v1': FridgeItem.encodeList([
        FridgeItem(
          id: 'same',
          name: 'Old milk',
          category: ItemCategory.dairy,
          expiry: today.subtract(const Duration(days: 1)),
        ),
        FridgeItem(
          id: 'same',
          name: 'New milk',
          category: ItemCategory.dairy,
          expiry: today.add(const Duration(days: 2)),
        ),
      ]),
    });
    final prefs = await SharedPreferences.getInstance();
    final cubit = FridgeCubit(prefs);

    await cubit.load();

    expect(cubit.state.items.map((item) => item.name), ['New milk']);
  });

  test('removeExpiredItems keeps a fresh item that shares an expired id',
      () async {
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    SharedPreferences.setMockInitialValues({
      'fridge_items_v1': FridgeItem.encodeList([
        FridgeItem(
          id: 'same',
          name: 'Old milk',
          category: ItemCategory.dairy,
          expiry: today.add(const Duration(days: 1)),
        ),
        FridgeItem(
          id: 'same',
          name: 'New milk',
          category: ItemCategory.dairy,
          expiry: today.add(const Duration(days: 9)),
        ),
      ]),
    });
    final prefs = await SharedPreferences.getInstance();
    final cubit = FridgeCubit(prefs);
    await cubit.load();
    expect(cubit.state.items, hasLength(2));

    final removed = await cubit.removeExpiredItems(
      now: today.add(const Duration(days: 2)),
    );

    expect(removed, 1);
    expect(cubit.state.items.map((item) => item.name), ['New milk']);
  });

  test('removeExpiredItems purges only dates already in the past', () async {
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    SharedPreferences.setMockInitialValues({
      'fridge_items_v1': FridgeItem.encodeList([
        FridgeItem(
          id: 'soon',
          name: 'Soon bread',
          category: ItemCategory.other,
          expiry: today.add(const Duration(days: 1)),
        ),
        FridgeItem(
          id: 'later',
          name: 'Later bread',
          category: ItemCategory.other,
          expiry: today.add(const Duration(days: 5)),
        ),
      ]),
    });
    final prefs = await SharedPreferences.getInstance();
    final cubit = FridgeCubit(prefs);
    await cubit.load();
    expect(cubit.state.items, hasLength(2));

    final removed = await cubit.removeExpiredItems(
      now: today.add(const Duration(days: 2)),
    );

    expect(removed, 1);
    expect(cubit.state.items.map((item) => item.id), ['later']);
    expect(prefs.getString('fridge_items_v1'), isNot(contains('Soon bread')));
  });

  test('expiry monitor reports each crossing once', () {
    final now = DateTime(2026, 1, 1);
    final entries = [
      ExpiryEntry(id: '1', name: 'Milk', expiry: now.add(const Duration(days: 2))),
    ];
    final monitor = ExpiryMonitor();

    expect(monitor.check(entries, now: now), hasLength(1));
    expect(monitor.check(entries, now: now), isEmpty);
    expect(ExpiryMonitor.report(entries, now: now), contains('USE SOON'));
  });
}
