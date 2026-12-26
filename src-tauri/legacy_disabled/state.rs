use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default, Clone)]
pub struct TaskRegistry {
    tasks: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
}

impl TaskRegistry {
    pub fn begin(&self, operation_id: &str) -> Result<Arc<AtomicBool>, String> {
        if operation_id.is_empty()
            || operation_id.len() > 128
            || !operation_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err("Некорректный идентификатор операции.".to_owned());
        }

        let mut tasks = self
            .tasks
            .lock()
            .map_err(|_| "Не удалось получить блокировку реестра операций.".to_owned())?;

        if tasks.contains_key(operation_id) {
            return Err("Операция с таким идентификатором уже выполняется.".to_owned());
        }

        let cancellation = Arc::new(AtomicBool::new(false));
        tasks.insert(operation_id.to_owned(), Arc::clone(&cancellation));
        Ok(cancellation)
    }

    pub fn cancel(&self, operation_id: &str) -> Result<bool, String> {
        let tasks = self
            .tasks
            .lock()
            .map_err(|_| "Не удалось получить блокировку реестра операций.".to_owned())?;

        if let Some(flag) = tasks.get(operation_id) {
            flag.store(true, Ordering::Release);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn finish(&self, operation_id: &str) {
        if let Ok(mut tasks) = self.tasks.lock() {
            tasks.remove(operation_id);
        }
    }
}
