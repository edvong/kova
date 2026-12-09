use kova::dsl::func::{Case, Coalesce};
use kova::Options;
use models::type_check::order::Order;
use models::type_check::user::User;

fn main() {
    let client = Options::in_memory().build().unwrap();

    // 1. Non-nullable Column<String> cannot accept Option<&str> or Option<String> in filter/between/in_list
    let _ = client.select::<User>().filter(User::name.eq(Some("alice")));
    let _ = client.select::<User>().filter(User::name.eq(None::<String>));
    let _ = client
        .select::<User>()
        .filter(User::id.in_list([Some(1_i32), None]));
    let _ = client
        .select::<User>()
        .filter(User::id.between(Some(1_i32), Some(10_i32)));

    // 2. Non-nullable Column<T> cannot accept nullable Column<Option<T>> in eq or math
    let _ = client.select::<User>().filter(User::name.eq(User::bio));
    let _ = client
        .select::<Order>()
        .filter(Order::amount.eq(Order::discount));
    let _ = client
        .select::<Order>()
        .columns(Order::amount.add(Order::discount));

    // 3. Non-nullable Column<T> cannot be assigned or incremented by Option<T> or Column<Option<T>>
    let _ = client.update::<User>().set(User::id.set(Some(1_i32)));
    let _ = client.update::<User>().set(User::id.increment(Some(1_i32)));
    let _ = client
        .update::<Order>()
        .set(Order::amount.set(Order::discount));

    // 4. Coalesce boundaries:
    // - First argument must be nullable (Option<T>) or Dynamic; non-nullable columns are rejected
    let _ = client.select::<User>().columns(Coalesce(User::id, 0_i32));
    let _ = client.select::<User>().columns(Coalesce(User::name, "fallback"));
    let _ = client.select::<Order>().columns(Coalesce(Order::amount, 0.0_f64));

    // - Fallback argument must be non-nullable; Option<T> or nullable columns are rejected
    let _ = client.select::<User>().columns(Coalesce(User::bio, Some("fallback")));
    let _ = client.select::<User>().columns(Coalesce(User::bio, None::<String>));
    let _ = client.select::<User>().columns(Coalesce(User::bio, User::bio));
    let _ = client.select::<Order>().columns(Coalesce(Order::discount, Order::discount));

    // 5. Case nullability boundaries:
    // - Case in `Then` state (without .else_()) outputs Static<Option<T>> and is rejected by non-nullable columns
    let _ = client.update::<User>().set(
        User::name.set(Case().when(User::id.eq(1)).then("Alice")),
    );
    let _ = client.select::<Order>().columns(
        Order::amount.add(Case().when(Order::is_active.eq(true)).then(10.0_f64)),
    );

    // - Case with .else_() where any branch is nullable (Option<T>) unifies to Static<Option<T>>
    let _ = client.update::<User>().set(
        User::name.set(
            Case()
                .when(User::id.eq(1))
                .then(User::bio)
                .else_("fallback"),
        ),
    );
}