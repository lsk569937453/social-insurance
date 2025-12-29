//! 养老金计算常量

/// 个人账户养老金计发月数表
/// 根据国发[2005]38号文件规定
pub const PAYOUT_MONTHS_TABLE: &[(u32, u32)] = &[
    (40, 233),
    (41, 230),
    (42, 226),
    (43, 223),
    (44, 220),
    (45, 216),
    (46, 212),
    (47, 208),
    (48, 204),
    (49, 199),
    (50, 195),
    (51, 190),
    (52, 185),
    (53, 180),
    (54, 175),
    (55, 170),
    (56, 164),
    (57, 158),
    (58, 152),
    (59, 145),
    (60, 139),
    (61, 132),
    (62, 125),
    (63, 117),
    (64, 109),
    (65, 101),
    (66, 93),
    (67, 84),
    (68, 75),
    (69, 65),
    (70, 56),
];

/// 默认当地上年度在岗职工月平均工资（元）
pub const DEFAULT_LOCAL_AVG_WAGE: f64 = 8000.0;

/// 默认个人账户累计额（元）
/// 假设：按平均工资的8%缴费，缴费年限为当前年限
pub const DEFAULT_PERSONAL_ACCOUNT_RATE: f64 = 0.08;

/// 获取计发月数
pub fn get_payout_months(age: u32) -> Option<u32> {
    PAYOUT_MONTHS_TABLE
        .iter()
        .find(|(retire_age, _)| *retire_age == age)
        .map(|(_, months)| *months)
}

/// 线性插值获取计发月数
pub fn interpolate_payout_months(age: u32) -> u32 {
    // 查找相邻的两个年龄点进行线性插值
    let mut lower: Option<(u32, u32)> = None;
    let mut upper: Option<(u32, u32)> = None;

    for &(retire_age, months) in PAYOUT_MONTHS_TABLE {
        if retire_age <= age {
            lower = Some((retire_age, months));
        }
        if retire_age >= age && upper.is_none() {
            upper = Some((retire_age, months));
        }
    }

    match (lower, upper) {
        (Some((l_age, l_months)), Some((u_age, u_months))) => {
            if l_age == u_age {
                l_months
            } else {
                // 线性插值
                l_months
                    - (l_months - u_months) * (age - l_age) as u32 / (u_age - l_age) as u32
            }
        }
        (Some((_, months)), None) => months,
        (None, Some((_, months))) => months,
        _ => 139, // 默认60岁的计发月数
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payout_months_exact() {
        assert_eq!(interpolate_payout_months(60), 139);
        assert_eq!(interpolate_payout_months(55), 170);
        assert_eq!(interpolate_payout_months(65), 101);
    }

    #[test]
    fn test_payout_months_interpolation() {
        // 测试插值
        let result = interpolate_payout_months(62);
        assert!(result > 100 && result < 140);
    }
}
