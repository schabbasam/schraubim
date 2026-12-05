
use std::cell::{ Cell, RefCell };
use std::rc::Rc;
use slint::{ Model, VecModel };
use crate::app::layout::task_height_px;
use crate::app::recurrence::SeriesMap;
use crate::core::task::Category;
use crate::{ CategoryItem, TaskForm };

// this struct stores all tasks in their layouts
#[derive(Clone)]
pub struct Store {
    // a VecModel is slints observable vector
    // Rc so it can be shared between closure captures
    pub left: Rc<VecModel<TaskForm>>,
    pub right: Rc<VecModel<TaskForm>>,
    pub scheduled: Rc<VecModel<TaskForm>>,
    
    pub categories: Rc<RefCell<Vec<Category>>>,
    pub category_items: Rc<VecModel<CategoryItem>>,
    pub series: Rc<RefCell<SeriesMap>>,
    pub editing: Rc<Cell<i32>>, // id of the task being edited, 0 = none
    pub base_week: i64, // week index at startup, all week offsets are relative to it
}
impl Store {

    // just creates three empty models
    pub fn new() -> Self {
        Self {
            left: Default::default(),
            right: Default::default(),
            scheduled: Default::default(),

            categories: Default::default(),
            category_items: Default::default(),
            series: Default::default(),
            editing: Default::default(),
            base_week: crate::app::clock::current_week_index(),
        }
    }

    // returns all tasks of a column
    pub fn panel_column(&self, col: i32) -> &Rc<VecModel<TaskForm>> {
        if col == 0 {
            &self.left
        } else {
            &self.right
        }
    }

    // search all three places to find where the task is
    pub fn find(&self, id: i32) -> Option<(&Rc<VecModel<TaskForm>>, usize)> {
        [&self.left, &self.right, &self.scheduled]
            .into_iter()
            // if im not wrong, find_map is the same as filter_map + find
            .find_map(|m| { // for each element m
                m.iter()    // look inside m
                    .position(|t| t.id == id)   // find the index of matching t
                    .map(|i| (m, i))            // if found, create a pair of m and index i
            })
    }
    
    // the panel with shorter column_height
    // used to balance the mansory layout
    pub fn shorter_panel_column(&self, hour_h: f32) -> &Rc<VecModel<TaskForm>> {
        if column_height(&self.left, hour_h) <= column_height(&self.right, hour_h) {
            &self.left
        } else {
            &self.right
        }
    }
    
    // locate a task by id across all columns
    // returns (owning model, index, clone of form)
    pub fn find_task(&self, id: i32)
    -> Option<(&Rc<VecModel<TaskForm>>, usize, TaskForm)> {
        let (m, i) = self.find(id)?;
        Some((m, i, m.row_data(i)?))
    }

    // evenly distribute all panel tasks
    pub fn balance_columns(&self, hour_h: f32) {
        let mut all: Vec<TaskForm> = self.left.iter()
            .chain(self.right.iter()).collect();
        let h = |t: &TaskForm| task_height_px(t.duration, hour_h);
        
        // this is how to sort floats in rust since there is no .sort() function
        all.sort_by(|a, b| h(b).total_cmp(&h(a))); // sort by hight descending

        let (mut l, mut r) = (Vec::new(), Vec::new());
        let (mut lh, mut rh) = (0.0f32, 0.0f32);

        for t in all {
            if lh <= rh {
                lh += h(&t);
                l.push(t);
            } else {
                rh += h(&t);
                r.push(t);
            }
        }

        self.left.set_vec(l);
        self.right.set_vec(r);
    }
}

// sum of all task's task_height_px
pub fn column_height(m: &VecModel<TaskForm>, hour_h: f32) -> f32 {
    // for each task t, do task_height_px() and sum it up
    m.iter().map(|t| task_height_px(t.duration, hour_h)).sum()
}


