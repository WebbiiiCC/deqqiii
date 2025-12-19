use std::collections::HashMap;
use crate::util::types::DataValue;

pub type ResourceError = String;

struct ResourceWrapper {
    resource: Box<dyn Resource>,
    ref_count: u16
}

pub(crate) struct Resources {
    resources: HashMap<u16, ResourceWrapper>,
    flag_empty: Vec<u16>
}

impl Resources {
    pub fn check_pop(&mut self, data: DataValue) -> Result<DataValue, ResourceError> {
        if let DataValue::Pointer(id) = data {
            self.notify_pop(&id)?;
        }
        Ok(data)
    }
    pub fn check_push(&mut self, data: DataValue) -> Result<DataValue, ResourceError> {
        if let DataValue::Pointer(id) = data {
            self.notify_push(&id)?;
        }
        Ok(data)
    }

    pub fn notify_pop(&mut self, id: &u16) -> Result<(), ResourceError> {
        if let Some(res) = self.resources.get_mut(id) {
            if res.ref_count == 0 {
                return Err(format!("Negative reference count on {}", id));
            }
            res.ref_count -= 1;
            if res.ref_count == 0 {
                self.flag_empty.push(*id);
            }
            Ok(())
        } else {
            Err(format!("Tried to {}crement reference count on invalid resource: {}", "de", *id))
        }
    }

    pub fn notify_push(&mut self, id: &u16) -> Result<(), ResourceError> {
        if let Some(res) = self.resources.get_mut(id) {
            res.ref_count += 1;
            Ok(())
        } else {
            Err(format!("Tried to {}crement reference count on invalid resource: {}", "in", *id))
        }
    }

    pub fn drop_unused(&mut self) {
        for id in &self.flag_empty {
            if let Some(res) = self.resources.remove(id) {
                if res.ref_count == 0 {
                    res.resource.drop_resource();
                }
            }
        }
        self.flag_empty.clear();
    }
}

impl Default for Resources {
    fn default() -> Self {
        Self {
            resources: HashMap::new(),
            flag_empty: Vec::new()
        }
    }
}

pub trait Resource {
    fn drop_resource(self: Box<Self>);
}