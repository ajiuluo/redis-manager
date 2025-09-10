use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type Tree = Rc<RefCell<TreeNode>>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TreeNode {
    label: String,
    key: String,
    children: Option<Vec<Tree>>,
    children_map: HashMap<String, Tree>, // 提速查找
}

// 用于前端的树节点结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisTreeNodeDto {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub node_type: String,
    pub children: Option<Vec<RedisTreeNodeDto>>,
}

impl TreeNode {
    fn new(label: String, key: String) -> Self {
        Self {
            label,
            key,
            children: None,
            children_map: HashMap::new(),
        }
    }

    pub fn build(keys: Vec<String>) -> Vec<Tree> {
        let mut root: HashMap<String, Tree> = HashMap::new();

        for key in keys {
            let mut current_node: Option<Tree> = None;
            let mut full_key = String::new();

            for part in key.split(':').collect::<Vec<&str>>() {
                if !full_key.is_empty() {
                    full_key.push(':');
                }
                full_key.push_str(part);

                let next_node = if let Some(ref parent) = current_node {
                    let mut parent_ref = parent.borrow_mut();
                    parent_ref
                        .children_map
                        .entry(part.to_string())
                        .or_insert_with(|| {
                            Rc::new(RefCell::new(TreeNode::new(
                                part.to_string(),
                                full_key.clone(),
                            )))
                        })
                        .clone()
                } else {
                    root.entry(part.to_string())
                        .or_insert_with(|| {
                            Rc::new(RefCell::new(TreeNode::new(
                                part.to_string(),
                                full_key.clone(),
                            )))
                        })
                        .clone()
                };

                current_node = Some(next_node)
            }
        }

        fn map_to_vec(map: &HashMap<String, Tree>) -> Vec<Tree> {
            let mut nodes: Vec<_> = map.values().cloned().collect(); // 先收集 Rc<TreeNode>

            nodes.sort_by(|a, b| {
                let a_has_children = !a.borrow().children_map.is_empty();
                let b_has_children = !b.borrow().children_map.is_empty();
                match b_has_children.cmp(&a_has_children) {
                    std::cmp::Ordering::Equal => a.borrow().label.cmp(&b.borrow().label),
                    ord => ord,
                }
            });
            nodes
                .into_iter()
                .map(|n| {
                    let mut node = n.borrow_mut();
                    if node.children_map.is_empty() {
                        node.children = None;
                    } else {
                        node.children = Some(map_to_vec(&node.children_map));
                    }
                    node.children_map = HashMap::new();
                    Rc::clone(&n)
                })
                .collect()
        }

        map_to_vec(&root)
    }

    // 将内部Tree结构转换为前端DTO
    pub fn build_dto(keys: Vec<String>) -> Vec<RedisTreeNodeDto> {
        let internal_trees = Self::build(keys.clone());
        
        fn convert_to_dto(tree: &Tree, original_keys: &[String]) -> RedisTreeNodeDto {
            let node = tree.borrow();
            let node_type = if node.children.is_some() && !node.children.as_ref().unwrap().is_empty() {
                "folder".to_string()
            } else {
                // 检查是否是实际的键
                if original_keys.contains(&node.key) {
                    "key".to_string()
                } else {
                    "folder".to_string()
                }
            };
            
            let children = if let Some(ref children) = node.children {
                if children.is_empty() {
                    None
                } else {
                    Some(children.iter().map(|child| convert_to_dto(child, original_keys)).collect())
                }
            } else {
                None
            };
            
            RedisTreeNodeDto {
                key: node.key.clone(),
                label: node.label.clone(),
                node_type,
                children,
            }
        }
        
        internal_trees.iter().map(|tree| convert_to_dto(tree, &keys)).collect()
    }
}
