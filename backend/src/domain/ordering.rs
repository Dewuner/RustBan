/// 排序间距与精度阈值。position 采用浮点取中值策略：
/// 拖到相邻两项之间时取二者均值，避免重排整列；间距过小时触发 rebalance。
pub const GAP: f64 = 65536.0;
const REBALANCE_THRESHOLD: f64 = 1e-6;

/// 根据前驱/后继的 position 计算新 position。
/// `prev=None` 表示置于最前，`next=None` 表示置于最后。
pub fn midpoint(prev: Option<f64>, next: Option<f64>) -> f64 {
    match (prev, next) {
        (None, None) => GAP,
        (None, Some(n)) => n / 2.0,
        (Some(p), None) => p + GAP,
        (Some(p), Some(n)) => (p + n) / 2.0,
    }
}

/// 判断相邻间距是否过小，需要整列 rebalance。
pub fn needs_rebalance(prev: Option<f64>, next: Option<f64>) -> bool {
    match (prev, next) {
        (Some(p), Some(n)) => (n - p).abs() < REBALANCE_THRESHOLD,
        _ => false,
    }
}

/// 对一列含 `count` 个元素的位置重新均匀分配（用于 rebalance）。
pub fn rebalanced_positions(count: usize) -> Vec<f64> {
    (0..count).map(|i| (i as f64 + 1.0) * GAP).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoint_between_two() {
        assert_eq!(midpoint(Some(100.0), Some(200.0)), 150.0);
    }

    #[test]
    fn midpoint_at_front() {
        assert_eq!(midpoint(None, Some(100.0)), 50.0);
    }

    #[test]
    fn midpoint_at_back() {
        assert_eq!(midpoint(Some(100.0), None), 100.0 + GAP);
    }

    #[test]
    fn midpoint_empty_list() {
        assert_eq!(midpoint(None, None), GAP);
    }

    #[test]
    fn needs_rebalance_detects_tiny_gap() {
        assert!(needs_rebalance(Some(100.0), Some(100.0 + 1e-9)));
        assert!(!needs_rebalance(Some(100.0), Some(150.0)));
    }

    #[test]
    fn rebalanced_positions_are_evenly_spaced() {
        let positions = rebalanced_positions(3);
        assert_eq!(positions, vec![GAP, 2.0 * GAP, 3.0 * GAP]);
    }
}
