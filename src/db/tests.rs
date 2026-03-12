// 单元测试模块
// Unit tests module

#[cfg(test)]
mod tests {
    use crate::db::repository;
    use rusqlite::Connection;
    use std::sync::Mutex;

    /// 创建测试数据库连接
    /// Create test database connection
    fn create_test_conn() -> Mutex<Connection> {
        let conn = Connection::open_in_memory().unwrap();
        repository::init_tables(&conn).unwrap();
        Mutex::new(conn)
    }

    /// 测试创建部门
    /// Test create department
    #[test]
    fn test_create_department() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let dept = repository::create_department(
            &mut conn,
            "测试部门".to_string(),
            Some("这是一个测试部门".to_string()),
        )
        .unwrap();

        assert_eq!(dept.name, "测试部门");
        assert_eq!(dept.description, Some("这是一个测试部门".to_string()));
    }

    /// 测试获取所有部门
    /// Test get all departments
    #[test]
    fn test_get_all_departments() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        // 创建两个部门
        repository::create_department(&mut conn, "部门1".to_string(), None).unwrap();
        repository::create_department(&mut conn, "部门2".to_string(), None).unwrap();

        let departments = repository::get_all_departments(&mut conn).unwrap();
        assert_eq!(departments.len(), 2);
    }

    /// 测试根据ID获取部门
    /// Test get department by ID
    #[test]
    fn test_get_department_by_id() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let created = repository::create_department(&mut conn, "测试部门".to_string(), None).unwrap();
        let found = repository::get_department_by_id(&mut conn, created.id).unwrap();

        assert_eq!(found.name, created.name);
    }

    /// 测试更新部门
    /// Test update department
    #[test]
    fn test_update_department() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let created = repository::create_department(&mut conn, "原名称".to_string(), None).unwrap();
        let updated = repository::update_department(
            &mut conn,
            created.id,
            Some("新名称".to_string()),
            Some("新描述".to_string()),
        )
        .unwrap();

        assert_eq!(updated.name, "新名称");
        assert_eq!(updated.description, Some("新描述".to_string()));
    }

    /// 测试删除部门
    /// Test delete department
    #[test]
    fn test_delete_department() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let created = repository::create_department(&mut conn, "待删除".to_string(), None).unwrap();
        repository::delete_department(&mut conn, created.id).unwrap();

        let result = repository::get_department_by_id(&mut conn, created.id);
        assert!(result.is_err());
    }

    /// 测试创建用户
    /// Test create user
    #[test]
    fn test_create_user() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        // 先创建部门
        let dept = repository::create_department(&mut conn, "技术部".to_string(), None).unwrap();

        let user = repository::create_user(
            &mut conn,
            "张三".to_string(),
            "zhangsan@test.com".to_string(),
            Some(dept.id),
        )
        .unwrap();

        assert_eq!(user.name, "张三");
        assert_eq!(user.email, "zhangsan@test.com");
        assert_eq!(user.department_id, Some(dept.id));
    }

    /// 测试获取所有用户
    /// Test get all users
    #[test]
    fn test_get_all_users() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        repository::create_user(&mut conn, "用户1".to_string(), "user1@test.com".to_string(), None).unwrap();
        repository::create_user(&mut conn, "用户2".to_string(), "user2@test.com".to_string(), None).unwrap();

        let users = repository::get_all_users(&mut conn).unwrap();
        assert_eq!(users.len(), 2);
    }

    /// 测试获取用户详情
    /// Test get user by ID
    #[test]
    fn test_get_user_by_id() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let created = repository::create_user(&mut conn, "测试用户".to_string(), "test@test.com".to_string(), None).unwrap();
        let found = repository::get_user_by_id(&mut conn, created.id).unwrap();

        assert_eq!(found.name, created.name);
    }

    /// 测试更新用户
    /// Test update user
    #[test]
    fn test_update_user() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let created = repository::create_user(&mut conn, "原名称".to_string(), "old@test.com".to_string(), None).unwrap();
        let updated = repository::update_user(
            &mut conn,
            created.id,
            Some("新名称".to_string()),
            Some("new@test.com".to_string()),
            None,
        )
        .unwrap();

        assert_eq!(updated.name, "新名称");
        assert_eq!(updated.email, "new@test.com");
    }

    /// 测试删除用户
    /// Test delete user
    #[test]
    fn test_delete_user() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let created = repository::create_user(&mut conn, "待删除".to_string(), "delete@test.com".to_string(), None).unwrap();
        repository::delete_user(&mut conn, created.id).unwrap();

        let result = repository::get_user_by_id(&mut conn, created.id);
        assert!(result.is_err());
    }

    /// 测试获取部门用户数量
    /// Test get department user count
    #[test]
    fn test_get_department_user_count() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let dept = repository::create_department(&mut conn, "技术部".to_string(), None).unwrap();
        repository::create_user(&mut conn, "用户1".to_string(), "u1@test.com".to_string(), Some(dept.id)).unwrap();
        repository::create_user(&mut conn, "用户2".to_string(), "u2@test.com".to_string(), Some(dept.id)).unwrap();

        let count = repository::get_department_user_count(&mut conn, dept.id).unwrap();
        assert_eq!(count, 2);
    }

    /// 测试获取部门名称
    /// Test get department name
    #[test]
    fn test_get_department_name() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let dept = repository::create_department(&mut conn, "技术部".to_string(), None).unwrap();

        let name = repository::get_department_name(&mut conn, Some(dept.id)).unwrap();
        assert_eq!(name, Some("技术部".to_string()));

        let none_name = repository::get_department_name(&mut conn, None).unwrap();
        assert_eq!(none_name, None);
    }

    /// 测试部门不存在时的错误
    /// Test department not found error
    #[test]
    fn test_department_not_found() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let result = repository::get_department_by_id(&mut conn, 999);
        assert!(result.is_err());
    }

    /// 测试用户不存在时的错误
    /// Test user not found error
    #[test]
    fn test_user_not_found() {
        let conn = create_test_conn();
        let mut conn = conn.lock().unwrap();

        let result = repository::get_user_by_id(&mut conn, 999);
        assert!(result.is_err());
    }
}
