pub fn lookup(table: &[Row], hand_total: i32, dealer_card: i32) -> Option<Decision> {
	table.iter().find(|row| row.key == hand_total)?.columns.iter().find(|col| col.key == dealer_card).map(|column| column.value)
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Decision {
	Surrender,
	Split,
	Double,
	Hit,
	Stand,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DealerDecision {
	Hit,
	Stand,
}

// Key: Players hand total
// Column: The columns of dealer and decision
pub struct Row {
	key: i32,
	columns: &'static [Column],
}

// Key: Dealers Up card
// Value: Playing Decision
struct Column {
	key: i32,
	value: Decision,
}

// All Surrender decisions
// The Key will the card value not the hand total
// Example 2,2 will be a key: 2 not 4
pub const SURRENDER_TABLE: &[Row] = &[
	Row {
		key: 15, 
		columns: &[
			Column {key:10, value: Decision::Surrender}, 
		]
	},
	Row {
		key: 16, 
		columns: &[
			Column {key:9, value: Decision::Surrender}, 
			Column {key:10, value: Decision::Surrender}, 
			Column {key:11, value: Decision::Surrender},
		]
	},
];

// All Hard Totals Split decisions
// The Key will the card value not the hand total
// Example 2,2 will be a key: 2 not 4
pub const HARD_SPLIT_TABLE: &[Row] = &[
	Row {
		key: 2, 
		columns: &[
			Column {key:2, value: Decision::Split}, 
			Column {key:3, value: Decision::Split}, 
			Column {key:4, value: Decision::Split}, 
			Column {key:5, value: Decision::Split}, 
			Column {key:6, value: Decision::Split}, 
			Column {key:7, value: Decision::Split}, 
		]
	},
	Row {
		key: 3, 
		columns: &[
			Column {key:2, value: Decision::Split}, 
			Column {key:3, value: Decision::Split}, 
			Column {key:4, value: Decision::Split}, 
			Column {key:5, value: Decision::Split}, 
			Column {key:6, value: Decision::Split}, 
			Column {key:7, value: Decision::Split}, 
		]
	},
	Row {
		key: 4, 
		columns: &[
			Column {key:5, value: Decision::Split}, 
			Column {key:6, value: Decision::Split},
		]
	},
	Row {
		key: 6, 
		columns: &[
			Column {key:2, value: Decision::Split}, 
			Column {key:3, value: Decision::Split}, 
			Column {key:4, value: Decision::Split}, 
			Column {key:5, value: Decision::Split}, 
			Column {key:6, value: Decision::Split}, 
		]
	},
	Row {
		key: 7, 
		columns: &[
			Column {key:2, value: Decision::Split}, 
			Column {key:3, value: Decision::Split}, 
			Column {key:4, value: Decision::Split}, 
			Column {key:5, value: Decision::Split}, 
			Column {key:6, value: Decision::Split}, 
			Column {key:7, value: Decision::Split}, 
		]
	},
	Row {
		key: 8, 
		columns: &[
			Column {key:2, value: Decision::Split}, 
			Column {key:3, value: Decision::Split}, 
			Column {key:4, value: Decision::Split}, 
			Column {key:5, value: Decision::Split}, 
			Column {key:6, value: Decision::Split}, 
			Column {key:7, value: Decision::Split}, 
			Column {key:8, value: Decision::Split}, 
			Column {key:9, value: Decision::Split}, 
			Column {key:10, value: Decision::Split}, 
			Column {key:11, value: Decision::Split}, 
		]
	},
	Row {
		key: 9, 
		columns: &[
			Column {key:2, value: Decision::Split}, 
			Column {key:3, value: Decision::Split}, 
			Column {key:4, value: Decision::Split}, 
			Column {key:5, value: Decision::Split}, 
			Column {key:6, value: Decision::Split}, 
			Column {key:8, value: Decision::Split}, 
			Column {key:9, value: Decision::Split}, 
		]
	},
];

// All Soft Totals Double decisions
pub const SOFT_DOUBLE_TABLE: &[Row] = &[
	Row {
		key: 3, 
		columns: &[
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
		]
	},
	Row {
		key: 4, 
		columns: &[
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
		]
	},
	Row {
		key: 5, 
		columns: &[
			Column {key:4, value: Decision::Double}, 
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
		]
	},
	Row {
		key: 6,
		columns: &[
			Column {key:4, value: Decision::Double}, 
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
		]
	},
	Row {
		key: 7, 
		columns: &[
			Column {key:3, value: Decision::Double}, 
			Column {key:4, value: Decision::Double}, 
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
		]
	},
	Row {
		key: 8, 
		columns: &[
			Column {key:2, value: Decision::Double}, 
			Column {key:3, value: Decision::Double}, 
			Column {key:4, value: Decision::Double}, 
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
		]
	},
	Row {
		key: 9, 
		columns: &[
			Column {key:6, value: Decision::Double}, 
		]
	},
];

// All Hard Totals Double decisions
pub const HARD_DOUBLE_TABLE: &[Row] = &[
	Row {
		key: 9, 
		columns: &[
			Column {key:3, value: Decision::Double}, 
			Column {key:4, value: Decision::Double},
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
		]
	},
	Row {
		key: 10, 
		columns: &[
			Column {key:2, value: Decision::Double}, 
			Column {key:3, value: Decision::Double}, 
			Column {key:4, value: Decision::Double},
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
			Column {key:7, value: Decision::Double},
			Column {key:8, value: Decision::Double}, 
			Column {key:9, value: Decision::Double}, 
		]
	},
	Row {
		key: 11, 
		columns: &[
			Column {key:2, value: Decision::Double}, 
			Column {key:3, value: Decision::Double}, 
			Column {key:4, value: Decision::Double},
			Column {key:5, value: Decision::Double}, 
			Column {key:6, value: Decision::Double}, 
			Column {key:7, value: Decision::Double},
			Column {key:8, value: Decision::Double}, 
			Column {key:9, value: Decision::Double}, 
			Column {key:10, value: Decision::Double}, 
			Column {key:11, value: Decision::Double}, 
		]
	},
];


// All Soft Totals Playing decisions
// After Splits and Double were taken into consideration
// so only hits and stands are left
pub const SOFT_DEFAULT_TABLE: &[Row] = &[
	Row {
		key: 2, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 3, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 4, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 5, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 6, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 7, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 8, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 9, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
	Row {
		key: 10, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
	Row {
		key: 11, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
];

// All Hard Totals Playing decisions
// After Splits and Double were taken into consideration
// so only hits and stands are left
pub const HARD_DEFAULT_TABLE: &[Row] = &[
	Row {
		key: 3, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 4, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 5, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 6, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 7, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 8, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 9, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 10, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 11, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Hit},
			Column {key:5, value: Decision::Hit}, 
			Column {key:6, value: Decision::Hit}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 12, 
		columns: &[
			Column {key:2, value: Decision::Hit}, 
			Column {key:3, value: Decision::Hit}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 13, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 14, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 15, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 16, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Hit},
			Column {key:8, value: Decision::Hit}, 
			Column {key:9, value: Decision::Hit}, 
			Column {key:10, value: Decision::Hit},
			Column {key:11, value: Decision::Hit},
		]
	},
	Row {
		key: 17, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
	Row {
		key: 18, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
	Row {
		key: 19, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
	Row {
		key: 20, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
	Row {
		key: 21, 
		columns: &[
			Column {key:2, value: Decision::Stand}, 
			Column {key:3, value: Decision::Stand}, 
			Column {key:4, value: Decision::Stand},
			Column {key:5, value: Decision::Stand}, 
			Column {key:6, value: Decision::Stand}, 
			Column {key:7, value: Decision::Stand},
			Column {key:8, value: Decision::Stand}, 
			Column {key:9, value: Decision::Stand}, 
			Column {key:10, value: Decision::Stand},
			Column {key:11, value: Decision::Stand},
		]
	},
];

#[cfg(test)] 
mod tests {
    use super::*;
    
    #[test]
    fn surrender_table_check() {
        assert_eq!(lookup(&SURRENDER_TABLE, 14, 11), None);
        assert_eq!(lookup(&SURRENDER_TABLE, 15, 10), Some(Decision::Surrender));
        assert_eq!(lookup(&SURRENDER_TABLE, 16, 9), Some(Decision::Surrender));
        assert_eq!(lookup(&SURRENDER_TABLE, 16, 10), Some(Decision::Surrender));
        assert_eq!(lookup(&SURRENDER_TABLE, 16, 11), Some(Decision::Surrender));
    }
    
    #[test]
    fn hard_split_table_check() {
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 2, 8), None);
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 2, 7), Some(Decision::Split));
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 3, 6), Some(Decision::Split));
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 4, 5), Some(Decision::Split));
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 5, 6), None);
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 6, 6), Some(Decision::Split));
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 6, 7), None);
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 7, 7), Some(Decision::Split));
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 8, 3), Some(Decision::Split));
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 9, 2), Some(Decision::Split));
        assert_eq!(lookup(&HARD_SPLIT_TABLE, 9, 7), None);
	}
    
    #[test]
    fn soft_double_table_check() {
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 2, 7), None);
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 3, 5), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 3, 6), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 4, 5), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 4, 6), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 5, 4), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 6, 4), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 7, 3), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 8, 2), Some(Decision::Double));
        assert_eq!(lookup(&SOFT_DOUBLE_TABLE, 9, 6), Some(Decision::Double));
	}
    
    #[test]
    fn hard_double_table_check() {
        assert_eq!(lookup(&HARD_DOUBLE_TABLE, 9, 11), None);
        assert_eq!(lookup(&HARD_DOUBLE_TABLE, 9, 5), Some(Decision::Double));
        assert_eq!(lookup(&HARD_DOUBLE_TABLE, 10, 9), Some(Decision::Double));
        assert_eq!(lookup(&HARD_DOUBLE_TABLE, 10, 9), Some(Decision::Double));
        assert_eq!(lookup(&HARD_DOUBLE_TABLE, 11, 11), Some(Decision::Double));
    }
    
    #[test]
    fn soft_default_table_check() {
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 2, 11), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 3, 11), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 4, 11), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 5, 6), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 6, 2), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 6, 8), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 7, 6), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 7, 11), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 8, 6), Some(Decision::Stand));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 8, 11), Some(Decision::Hit));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 9, 11), Some(Decision::Stand));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 10, 11), Some(Decision::Stand));
        assert_eq!(lookup(&SOFT_DEFAULT_TABLE, 11, 11), Some(Decision::Stand));
    }
    
    #[test]
    fn hard_default_table_check() {
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 4, 5), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 5, 9), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 6, 9), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 7, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 8, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 9, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 10, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 11, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 12, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 13, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 14, 11), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 15, 6), Some(Decision::Stand));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 16, 2), Some(Decision::Stand));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 16, 8), Some(Decision::Hit));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 17, 11), Some(Decision::Stand));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 18, 11), Some(Decision::Stand));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 19, 11), Some(Decision::Stand));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 20, 11), Some(Decision::Stand));
        assert_eq!(lookup(&HARD_DEFAULT_TABLE, 21, 11), Some(Decision::Stand));
    }
}