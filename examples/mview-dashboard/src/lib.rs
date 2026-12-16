//! Interactive Dashboard with `mview!` - showcasing all syntax sugar

use serde::{Deserialize, Serialize};
use veloasm::{interval, mview, signal, DomNode, RwSignal};

// ============================================================================
// Mock Data Models
// ============================================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Metric {
    id: String,
    label: String,
    value: f64,
    change: f64,
    trend: Trend,
    icon: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Trend {
    Up,
    Down,
    Neutral,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Order {
    id: String,
    customer: String,
    email: String,
    amount: f64,
    status: OrderStatus,
    date: String,
    items: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
enum OrderStatus {
    Pending,
    Processing,
    Shipped,
    Delivered,
    Cancelled,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ChartDataPoint {
    label: String,
    value: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Activity {
    id: String,
    user: String,
    action: String,
    time: String,
    icon: String,
}

// ============================================================================
// Mock Data Generators
// ============================================================================

fn mock_metrics() -> Vec<Metric> {
    vec![
        Metric {
            id: "revenue".into(),
            label: "Total Revenue".into(),
            value: 128450.00,
            change: 12.5,
            trend: Trend::Up,
            icon: "💰".into(),
        },
        Metric {
            id: "orders".into(),
            label: "Total Orders".into(),
            value: 1234.0,
            change: 8.2,
            trend: Trend::Up,
            icon: "📦".into(),
        },
        Metric {
            id: "customers".into(),
            label: "Active Customers".into(),
            value: 567.0,
            change: -2.1,
            trend: Trend::Down,
            icon: "👥".into(),
        },
        Metric {
            id: "conversion".into(),
            label: "Conversion Rate".into(),
            value: 3.24,
            change: 0.5,
            trend: Trend::Up,
            icon: "📈".into(),
        },
    ]
}

fn mock_orders() -> Vec<Order> {
    vec![
        Order {
            id: "ORD-001".into(),
            customer: "Acme Corp".into(),
            email: "orders@acme.com".into(),
            amount: 2450.00,
            status: OrderStatus::Delivered,
            date: "2024-01-15".into(),
            items: 12,
        },
        Order {
            id: "ORD-002".into(),
            customer: "Globex Inc".into(),
            email: "procurement@globex.com".into(),
            amount: 890.50,
            status: OrderStatus::Shipped,
            date: "2024-01-14".into(),
            items: 5,
        },
        Order {
            id: "ORD-003".into(),
            customer: "Wayne Enterprises".into(),
            email: "supply@wayne.com".into(),
            amount: 15600.00,
            status: OrderStatus::Processing,
            date: "2024-01-13".into(),
            items: 28,
        },
        Order {
            id: "ORD-004".into(),
            customer: "Stark Industries".into(),
            email: "logistics@stark.com".into(),
            amount: 3200.75,
            status: OrderStatus::Pending,
            date: "2024-01-12".into(),
            items: 8,
        },
        Order {
            id: "ORD-005".into(),
            customer: "Umbrella Corp".into(),
            email: "ops@umbrella.com".into(),
            amount: 540.00,
            status: OrderStatus::Cancelled,
            date: "2024-01-11".into(),
            items: 3,
        },
        Order {
            id: "ORD-006".into(),
            customer: "Cyberdyne Systems".into(),
            email: "procure@cyberdyne.com".into(),
            amount: 8750.25,
            status: OrderStatus::Delivered,
            date: "2024-01-10".into(),
            items: 15,
        },
        Order {
            id: "ORD-007".into(),
            customer: "Massive Dynamic".into(),
            email: "supply@massivedynamic.com".into(),
            amount: 12300.00,
            status: OrderStatus::Shipped,
            date: "2024-01-09".into(),
            items: 22,
        },
        Order {
            id: "ORD-008".into(),
            customer: "Initech".into(),
            email: "orders@initech.com".into(),
            amount: 680.00,
            status: OrderStatus::Pending,
            date: "2024-01-08".into(),
            items: 4,
        },
    ]
}

fn mock_revenue_chart() -> Vec<ChartDataPoint> {
    vec![
        ChartDataPoint {
            label: "Mon".into(),
            value: 12000.0,
        },
        ChartDataPoint {
            label: "Tue".into(),
            value: 19000.0,
        },
        ChartDataPoint {
            label: "Wed".into(),
            value: 15000.0,
        },
        ChartDataPoint {
            label: "Thu".into(),
            value: 22000.0,
        },
        ChartDataPoint {
            label: "Fri".into(),
            value: 18000.0,
        },
        ChartDataPoint {
            label: "Sat".into(),
            value: 25000.0,
        },
        ChartDataPoint {
            label: "Sun".into(),
            value: 16000.0,
        },
    ]
}

fn mock_orders_chart() -> Vec<ChartDataPoint> {
    vec![
        ChartDataPoint {
            label: "Week 1".into(),
            value: 45.0,
        },
        ChartDataPoint {
            label: "Week 2".into(),
            value: 52.0,
        },
        ChartDataPoint {
            label: "Week 3".into(),
            value: 38.0,
        },
        ChartDataPoint {
            label: "Week 4".into(),
            value: 61.0,
        },
        ChartDataPoint {
            label: "Week 5".into(),
            value: 55.0,
        },
        ChartDataPoint {
            label: "Week 6".into(),
            value: 67.0,
        },
    ]
}

fn mock_activities() -> Vec<Activity> {
    vec![
        Activity {
            id: "1".into(),
            user: "Sarah Chen".into(),
            action: "placed order ORD-009".into(),
            time: "2 min ago".into(),
            icon: "🛒".into(),
        },
        Activity {
            id: "2".into(),
            user: "Mike Johnson".into(),
            action: "updated profile".into(),
            time: "15 min ago".into(),
            icon: "👤".into(),
        },
        Activity {
            id: "3".into(),
            user: "Emily Davis".into(),
            action: "left review".into(),
            time: "1 hour ago".into(),
            icon: "⭐".into(),
        },
        Activity {
            id: "4".into(),
            user: "James Wilson".into(),
            action: "cancelled order".into(),
            time: "3 hours ago".into(),
            icon: "❌".into(),
        },
        Activity {
            id: "5".into(),
            user: "Lisa Anderson".into(),
            action: "referred new customer".into(),
            time: "5 hours ago".into(),
            icon: "🔗".into(),
        },
        Activity {
            id: "6".into(),
            user: "David Brown".into(),
            action: "upgraded subscription".into(),
            time: "1 day ago".into(),
            icon: "⬆️".into(),
        },
    ]
}

// ============================================================================
// Dashboard State
// ============================================================================

struct DashboardState {
    metrics: RwSignal<Vec<Metric>>,
    orders: RwSignal<Vec<Order>>,
    revenue_chart: RwSignal<Vec<ChartDataPoint>>,
    orders_chart: RwSignal<Vec<ChartDataPoint>>,
    activities: RwSignal<Vec<Activity>>,
    search_query: RwSignal<String>,
    status_filter: RwSignal<String>,
    sort_column: RwSignal<String>,
    sort_ascending: RwSignal<bool>,
    active_tab: RwSignal<Tab>,
    sidebar_open: RwSignal<bool>,
    theme_dark: RwSignal<bool>,
    notifications: RwSignal<u32>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tab {
    Overview,
    Orders,
    Analytics,
    Activity,
}

impl DashboardState {
    fn new() -> Self {
        Self {
            metrics: signal(mock_metrics()),
            orders: signal(mock_orders()),
            revenue_chart: signal(mock_revenue_chart()),
            orders_chart: signal(mock_orders_chart()),
            activities: signal(mock_activities()),
            search_query: signal(String::new()),
            status_filter: signal(String::new()),
            sort_column: signal("date".into()),
            sort_ascending: signal(false),
            active_tab: signal(Tab::Overview),
            sidebar_open: signal(true),
            theme_dark: signal(false),
            notifications: signal(3),
        }
    }

    fn filtered_orders(&self) -> Vec<Order> {
        let query = self.search_query.get().to_lowercase();
        let filter = self.status_filter.get();
        let sort_col = self.sort_column.get();
        let ascending = self.sort_ascending.get();

        let mut result: Vec<Order> = self
            .orders
            .get()
            .into_iter()
            .filter(|o| {
                let matches_search = query.is_empty()
                    || o.id.to_lowercase().contains(&query)
                    || o.customer.to_lowercase().contains(&query)
                    || o.email.to_lowercase().contains(&query);
                let matches_filter = filter.is_empty() || format!("{:?}", o.status) == filter;
                matches_search && matches_filter
            })
            .collect();

        result.sort_by(|a, b| {
            let cmp = match sort_col.as_str() {
                "id" => a.id.cmp(&b.id),
                "customer" => a.customer.cmp(&b.customer),
                "amount" => a.amount.partial_cmp(&b.amount).unwrap(),
                "status" => format!("{:?}", a.status).cmp(&format!("{:?}", b.status)),
                "date" => a.date.cmp(&b.date),
                _ => a.date.cmp(&b.date),
            };
            if ascending {
                cmp
            } else {
                cmp.reverse()
            }
        });

        result
    }
}

// ============================================================================
// Components
// ============================================================================

#[veloasm::component]
fn MetricCard(icon: String, lbl: String, value: f64, change: f64, trend: Trend, children: Option<DomNode>) -> DomNode {
    let change_sign = if change >= 0.0 { "+" } else { "" };

    mview! {
        div class="metric-card" {
            div class="metric-header" {
                span class="metric-icon" { icon }
                span class="metric-label" { lbl }
            }
            div class="metric-value" { format!("{:.2}", value) }
            div class={ move || if trend == Trend::Up { "metric-change trend-up".to_string() } else if trend == Trend::Down { "metric-change trend-down".to_string() } else { "metric-change".to_string() } } {
                span { format!("{} {:.1}%", change_sign, change) }
                @if trend == Trend::Up { "↑" } @else if trend == Trend::Down { "↓" } @else { "→" }
            }
        }
    }
}

#[veloasm::component]
fn StatusBadge(status: OrderStatus, children: Option<DomNode>) -> DomNode {
    let (cls, label) = match status {
        OrderStatus::Pending => ("badge-pending", "Pending"),
        OrderStatus::Processing => ("badge-processing", "Processing"),
        OrderStatus::Shipped => ("badge-shipped", "Shipped"),
        OrderStatus::Delivered => ("badge-delivered", "Delivered"),
        OrderStatus::Cancelled => ("badge-cancelled", "Cancelled"),
    };
    mview! {
        span class="badge" class={ move || cls.to_string() } { label }
    }
}

#[veloasm::component]
fn ChartBar(label: String, value: f64, max: f64, color: String, children: Option<DomNode>) -> DomNode {
    let height_pct = (value / max * 100.0).min(100.0);
    let title_text = format!("{}: {}", label, value);
    mview! {
        div class="chart-bar" {
            div class="bar-fill" style:height={ move || format!("{}%", height_pct) } style:background={ move || color.clone() } title={ title_text } {}
            span class="bar-label" { label }
            span class="bar-value" { format!("{:.0}", value) }
        }
    }
}

#[veloasm::component]
fn ActivityItem(user: String, action: String, time: String, icon: String, children: Option<DomNode>) -> DomNode {
    mview! {
        div class="activity-item" {
            span class="activity-icon" { icon }
            div class="activity-content" {
                div class="activity-user" { user }
                div class="activity-action" { action }
                span class="activity-time" { time }
            }
        }
    }
}

#[veloasm::component]
fn DataTable(
    orders: Vec<Order>,
    sort_column: RwSignal<String>,
    sort_ascending: RwSignal<bool>,
    children: Option<DomNode>,
) -> DomNode {
    mview! {
        div class="data-table-container" {
            table class="data-table" {
                thead {
                    tr {
                        @for col in ["ID", "Customer", "Email", "Amount", "Status", "Date", "Items"] {
                            th @click={
                                let col = col.to_string();
                                move |_| { sort_column.set(col.clone()); sort_ascending.set(!sort_ascending.get()) }
                            } {
                                { col }
                                @if sort_column.get() == col {
                                    @if sort_ascending.get() { " ↑" } @else { " ↓" }
                                }
                            }
                        }
                    }
                }
                tbody {
                    @for order in orders {
                        tr {
                            td { {order.id} }
                            td { {order.customer} }
                            td { {order.email} }
                            td { format!("${:.2}", order.amount) }
                            td { StatusBadge { status=order.status.clone() } }
                            td { {order.date} }
                            td { {order.items} }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Main Dashboard View
// ============================================================================

fn dashboard() -> DomNode {
    let state: &'static DashboardState = Box::leak(Box::new(DashboardState::new()));

    // Simulate real-time updates
    let metrics_clone = state.metrics.clone();
    interval(30000, move || {
        let mut metrics = metrics_clone.get();
        for m in &mut metrics {
            m.value += (rand::random::<f64>() - 0.5) * 100.0;
            m.change += (rand::random::<f64>() - 0.5) * 2.0;
            m.trend = if m.change > 0.0 {
                Trend::Up
            } else if m.change < 0.0 {
                Trend::Down
            } else {
                Trend::Neutral
            };
        }
        metrics_clone.set(metrics);
    });

    let activities_clone = state.activities.clone();
    let notifications_clone = state.notifications.clone();
    interval(60000, move || {
        let mut acts = activities_clone.get();
        let new_act = Activity {
            id: format!("{}", acts.len() + 1),
            user: "System".into(),
            action: "automated sync completed".into(),
            time: "just now".into(),
            icon: "🔄".into(),
        };
        acts.insert(0, new_act);
        if acts.len() > 10 {
            acts.pop();
        }
        activities_clone.set(acts);
        notifications_clone.set(notifications_clone.get() + 1);
    });

    let rev_max = state
        .revenue_chart
        .get()
        .iter()
        .map(|d| d.value)
        .fold(0.0, f64::max);
    let ord_max = state
        .orders_chart
        .get()
        .iter()
        .map(|d| d.value)
        .fold(0.0, f64::max);
    let mut status_counts: std::collections::HashMap<OrderStatus, usize> =
        std::collections::HashMap::new();
    for order in state.orders.get() {
        *status_counts.entry(order.status.clone()).or_insert(0) += 1;
    }
    let order_total = state.orders.get().len() as f64;

    mview! {
        div class={ move || if state.theme_dark.get() { "dashboard dark".to_string() } else { "dashboard".to_string() } } {
            // Header
            header class="dashboard-header" {
                div class="header-left" {
                    button class="hamburger" @click={ move |_| state.sidebar_open.set(!state.sidebar_open.get()) } { "☰" }
                    h1 class="logo" { "Dashboard" }
                }
                div class="header-center" {
                    input class="search-input" type="search" placeholder="Search orders, customers..."
                        bind:value={ state.search_query }
                    {}
                }
                div class="header-right" {
                    button @click={ move |_| state.theme_dark.set(!state.theme_dark.get()) }
                        class={ move || if state.theme_dark.get() { "theme-toggle active".to_string() } else { "theme-toggle".to_string() } }
                        title={ if state.theme_dark.get() { "Switch to light mode".to_string() } else { "Switch to dark mode".to_string() } }
                    {
                        @if state.theme_dark.get() { "☀️" } @else { "🌙" }
                    }
                    div @click={ move |_| state.notifications.set(0) }
                        class={ move || if state.notifications.get() > 0 { "notification-bell has-notifications".to_string() } else { "notification-bell".to_string() } } {
                        "🔔"
                        @if state.notifications.get() > 0 {
                            span class="badge-count" { {state.notifications.get()} }
                        }
                    }
                    div class="user-avatar" { "JD" }
                }
            }

            // Sidebar
            aside class={ move || if state.sidebar_open.get() { "sidebar open".to_string() } else { "sidebar closed".to_string() } } {
                nav class="sidebar-nav" {
                    div class="sidebar-section" {
                        h3 { "Dashboard" }
                        button @click={ move |_| state.active_tab.set(Tab::Overview) }
                            class={ move || if state.active_tab.get() == Tab::Overview { "tab-button active".to_string() } else { "tab-button".to_string() } } { "📊 Overview" }
                        button @click={ move |_| state.active_tab.set(Tab::Orders) }
                            class={ move || if state.active_tab.get() == Tab::Orders { "tab-button active".to_string() } else { "tab-button".to_string() } } { "📦 Orders" }
                        button @click={ move |_| state.active_tab.set(Tab::Analytics) }
                            class={ move || if state.active_tab.get() == Tab::Analytics { "tab-button active".to_string() } else { "tab-button".to_string() } } { "📈 Analytics" }
                        button @click={ move |_| state.active_tab.set(Tab::Activity) }
                            class={ move || if state.active_tab.get() == Tab::Activity { "tab-button active".to_string() } else { "tab-button".to_string() } } { "🔔 Activity" }
                    }
                    div class="sidebar-section" {
                        h3 { "Filters" }
                        select class="status-filter" bind:value={ state.status_filter } {
                            option value="" { "All Statuses" }
                            option value="Pending" { "Pending" }
                            option value="Processing" { "Processing" }
                            option value="Shipped" { "Shipped" }
                            option value="Delivered" { "Delivered" }
                            option value="Cancelled" { "Cancelled" }
                        }
                    }
                    div class="sidebar-section" {
                        h3 { "Quick Actions" }
                        button class="action-btn" @click={ move |_| { state.orders.set(mock_orders()); state.metrics.set(mock_metrics()); } } { "🔄 Refresh Data" }
                        button class="action-btn" @click={ move |_| { /* export logic */ } } { "📥 Export CSV" }
                        button class="action-btn" @click={ move |_| { state.theme_dark.set(!state.theme_dark.get()) } } { "🎨 Toggle Theme" }
                    }
                }
            }

            // Main Content
            main class="dashboard-main" {
                @if state.active_tab.get() == Tab::Overview {
                    div class="tab-content" {
                        // Metrics Grid
                        section class="metrics-grid" {
                            @for metric in state.metrics.get() {
                                MetricCard {
                                    icon=metric.icon.clone(),
                                    lbl=metric.label.clone(),
                                    value=metric.value,
                                    change=metric.change,
                                    trend=metric.trend.clone()
                                }
                            }
                        }

                        // Charts Row
                        div class="charts-row" {
                            div class="chart-card" {
                                h3 { "Revenue (Last 7 Days)" }
                                div class="chart-bars" {
                                    @for point in state.revenue_chart.get() {
                                        ChartBar {
                                            label=point.label.clone(),
                                            value=point.value,
                                            max=rev_max,
                                            color={ "#3b82f6".to_string() }
                                        }
                                    }
                                }
                            }
                            div class="chart-card" {
                                h3 { "Orders (Last 6 Weeks)" }
                                div class="chart-bars" {
                                    @for point in state.orders_chart.get() {
                                        ChartBar {
                                            label=point.label.clone(),
                                            value=point.value,
                                            max=ord_max,
                                            color={ "#10b981".to_string() }
                                        }
                                    }
                                }
                            }
                        }

                        // Recent Activity
                        div class="activity-feed" {
                            h3 { "Recent Activity" }
                            @for activity in state.activities.get() {
                                ActivityItem {
                                    user=activity.user.clone(),
                                    action=activity.action.clone(),
                                    time=activity.time.clone(),
                                    icon=activity.icon.clone()
                                }
                            }
                        }
                    }
                }

                @if state.active_tab.get() == Tab::Orders {
                    div class="tab-content" {
                        div class="orders-header" {
                            h2 { "Orders" }
                            span class="count" { format!("{} orders", state.filtered_orders().len()) }
                        }
                        DataTable {
                            orders=state.filtered_orders(),
                            sort_column=state.sort_column.clone(),
                            sort_ascending=state.sort_ascending.clone()
                        }
                    }
                }

                @if state.active_tab.get() == Tab::Analytics {
                    div class="tab-content" {
                        h2 { "Analytics Deep Dive" }
                        div class="analytics-grid" {
                            div class="analytics-card" {
                                h3 { "Revenue Trend" }
                                div class="chart-bars large" {
                                    @for point in state.revenue_chart.get() {
                                        ChartBar {
                                            label=point.label.clone(),
                                            value=point.value,
                                            max=rev_max,
                                            color={ "#3b82f6".to_string() }
                                        }
                                    }
                                }
                            }
                            div class="analytics-card" {
                                h3 { "Order Volume" }
                                div class="chart-bars large" {
                                    @for point in state.orders_chart.get() {
                                        ChartBar {
                                            label=point.label.clone(),
                                            value=point.value,
                                            max=ord_max,
                                            color={ "#10b981".to_string() }
                                        }
                                    }
                                }
                            }
                            div class="analytics-card" {
                                h3 { "Status Distribution" }
                                div class="status-distribution" {
                                    @for (status, count) in status_counts.clone() {
                                        div class="status-bar" {
                                            span { format!("{:?}", status) }
                                            div class="bar-container" {
                                                div class="bar-fill" style:width={ move || format!("{}%", (count as f64 / order_total) * 100.0) } {}
                                            }
                                            span { format!("{} ({:.0}%)", count, (count as f64 / order_total) * 100.0) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                @if state.active_tab.get() == Tab::Activity {
                    div class="tab-content" {
                        h2 { "Activity Feed" }
                        div class="activity-list" {
                            @for activity in state.activities.get() {
                                ActivityItem {
                                    user=activity.user.clone(),
                                    action=activity.action.clone(),
                                    time=activity.time.clone(),
                                    icon=activity.icon.clone()
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Entry Point
// ============================================================================

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    veloasm::mount(dashboard());
}

// For testing
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_data_is_well_formed() {
        assert!(!mock_metrics().is_empty());
        assert!(!mock_orders().is_empty());
        assert!(!mock_activities().is_empty());
    }
}
