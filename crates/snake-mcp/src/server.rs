use serde_json::{json, Value};
use snake_core::{Direction, GameConfig, GameMode, MazePreset, RetroTheme, SnakeGame, ThemeId};

pub struct McpServer {
    pub game: SnakeGame,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl McpServer {
    pub fn new() -> Self {
        Self {
            game: SnakeGame::new(GameConfig::default()),
        }
    }

    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }

        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                });
                return Some(err.to_string());
            }
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        // Notifications have no id and expect no response.
        if id.is_none() || method.starts_with("notifications/") {
            return None;
        }
        let id = id.unwrap_or(Value::Null);

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {},
                        "resources": {}
                    },
                    "serverInfo": {
                        "name": "retro-snake-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "ping" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {}
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": Self::tool_definitions()
                }
            }),
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let result = self.call_tool(name, &args);
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": result
                })
            }
            "resources/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "resources": [
                        {
                            "uri": "snake://board/ascii",
                            "name": "Retro Snake ASCII Board",
                            "description": "Current game board rendered as retro ASCII art",
                            "mimeType": "text/plain"
                        },
                        {
                            "uri": "snake://state/json",
                            "name": "Retro Snake JSON State",
                            "description": "Full serialized state of the current Snake game",
                            "mimeType": "application/json"
                        }
                    ]
                }
            }),
            "resources/read" => {
                let uri = params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
                match uri {
                    "snake://board/ascii" => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "contents": [{
                                "uri": uri,
                                "mimeType": "text/plain",
                                "text": self.game.render_ascii()
                            }]
                        }
                    }),
                    "snake://state/json" => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "contents": [{
                                "uri": uri,
                                "mimeType": "application/json",
                                "text": serde_json::to_string_pretty(&self.game).unwrap_or_default()
                            }]
                        }
                    }),
                    _ => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32602, "message": format!("Unknown resource URI: {uri}") }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }),
        };

        Some(response.to_string())
    }

    fn tool_definitions() -> Value {
        json!([
            {
                "name": "new_game",
                "description": "Start a new retro Snake game with optional mode, maze preset, speed level, and grid dimensions.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "mode": { "type": "string", "enum": ["classic", "wrap"], "description": "Wall behavior: classic walls or wrap-around edges." },
                        "maze": { "type": "string", "enum": ["none", "box", "tunnel", "pillars"], "description": "Classic obstacle maze preset." },
                        "speed": { "type": "integer", "minimum": 1, "maximum": 5, "description": "Speed level from 1 (slowest) to 5 (fastest)." },
                        "width": { "type": "integer", "minimum": 8, "maximum": 40 },
                        "height": { "type": "integer", "minimum": 8, "maximum": 32 }
                    }
                }
            },
            {
                "name": "set_direction",
                "description": "Queue a movement direction (up, down, left, right) without advancing a tick.",
                "inputSchema": {
                    "type": "object",
                    "required": ["direction"],
                    "properties": {
                        "direction": { "type": "string", "enum": ["up", "down", "left", "right"] }
                    }
                }
            },
            {
                "name": "step",
                "description": "Advance the game by N ticks (default 1), optionally queuing a direction first.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "direction": { "type": "string", "enum": ["up", "down", "left", "right"] },
                        "steps": { "type": "integer", "minimum": 1, "maximum": 50, "default": 1 }
                    }
                }
            },
            {
                "name": "get_state",
                "description": "Get the current Snake game state (JSON + ASCII board).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "get_valid_moves",
                "description": "List safe next directions that do not immediately hit a wall, obstacle, or snake body.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "toggle_pause",
                "description": "Pause or resume the current Snake game.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "list_themes",
                "description": "List available modernized 2000s retro color themes.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "get_stats",
                "description": "Get compact gameplay statistics (score, high_score, combo, length, foods_eaten, ticks, speed, mode, maze, status, power-ups, achievements).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "auto_step",
                "description": "Run built-in smart autopilot for N ticks, choosing safe moves toward food.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "steps": { "type": "integer", "minimum": 1, "maximum": 100, "default": 10 }
                    }
                }
            }
        ])
    }

    fn call_tool(&mut self, name: &str, args: &Value) -> Value {
        match name {
            "new_game" => {
                let mut cfg = self.game.config;
                if let Some(mode) = args.get("mode").and_then(|v| v.as_str()) {
                    cfg.mode = match mode {
                        "wrap" => GameMode::WrapAround,
                        _ => GameMode::ClassicWalls,
                    };
                }
                if let Some(maze) = args.get("maze").and_then(|v| v.as_str()) {
                    cfg.maze = match maze {
                        "box" => MazePreset::Box,
                        "tunnel" => MazePreset::Tunnel,
                        "pillars" => MazePreset::Pillars,
                        _ => MazePreset::None,
                    };
                }
                if let Some(speed) = args.get("speed").and_then(|v| v.as_u64()) {
                    cfg.speed_level = speed.clamp(1, 5) as u8;
                }
                if let Some(w) = args.get("width").and_then(|v| v.as_i64()) {
                    cfg.width = w.clamp(8, 40) as i32;
                }
                if let Some(h) = args.get("height").and_then(|v| v.as_i64()) {
                    cfg.height = h.clamp(8, 32) as i32;
                }
                let prev_hi = self.game.high_score;
                self.game = SnakeGame::new(cfg);
                self.game.high_score = prev_hi;
                self.game.start();
                Self::ok_text(format!("Started new game!\n\n{}", self.game.render_ascii()))
            }
            "set_direction" => {
                let Some(dir_str) = args.get("direction").and_then(|v| v.as_str()) else {
                    return Self::err_text("Missing 'direction' argument");
                };
                let Some(dir) = Self::parse_dir(dir_str) else {
                    return Self::err_text("Invalid direction; expected up, down, left, or right");
                };
                let accepted = self.game.queue_direction(dir);
                Self::ok_text(format!("Direction {:?} queued: {}", dir, accepted))
            }
            "step" => {
                if let Some(dir_str) = args.get("direction").and_then(|v| v.as_str()) {
                    if let Some(dir) = Self::parse_dir(dir_str) {
                        self.game.queue_direction(dir);
                    } else {
                        return Self::err_text(
                            "Invalid direction; expected up, down, left, or right",
                        );
                    }
                }
                let steps = args
                    .get("steps")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(1)
                    .clamp(1, 50);
                let mut events = Vec::with_capacity(steps as usize);
                for _ in 0..steps {
                    let ev = self.game.tick();
                    events.push(ev);
                    if matches!(
                        ev,
                        snake_core::TickEvent::GameOver | snake_core::TickEvent::Ignored
                    ) {
                        break;
                    }
                }
                Self::ok_text(format!(
                    "Events: {:?}\n\n{}",
                    events,
                    self.game.render_ascii()
                ))
            }
            "get_state" => {
                let json_state = serde_json::to_string_pretty(&self.game).unwrap_or_default();
                Self::ok_text(format!("{}\n\n{}", self.game.render_ascii(), json_state))
            }
            "get_valid_moves" => {
                let moves = self.game.valid_directions();
                Self::ok_text(serde_json::to_string_pretty(&moves).unwrap_or_default())
            }
            "toggle_pause" => {
                self.game.toggle_pause();
                Self::ok_text(format!("Status is now {:?}", self.game.status))
            }
            "list_themes" => {
                let themes: Vec<RetroTheme> = ThemeId::ALL
                    .iter()
                    .copied()
                    .map(RetroTheme::from_id)
                    .collect();
                Self::ok_text(serde_json::to_string_pretty(&themes).unwrap_or_default())
            }
            "get_stats" => {
                let stats = json!({
                    "score": self.game.score,
                    "high_score": self.game.high_score,
                    "combo": self.game.combo,
                    "length": self.game.snake.len(),
                    "foods_eaten": self.game.foods_eaten,
                    "ticks": self.game.ticks,
                    "speed_level": self.game.config.speed_level,
                    "mode": self.game.config.mode,
                    "maze": self.game.config.maze,
                    "status": self.game.status,
                    "shield_charges": self.game.shield_charges,
                    "power_ups_collected": self.game.power_ups_collected,
                    "active_power_up": self.game.active_power_up,
                    "power_up": self.game.power_up,
                    "achievements": self.game.unlocked_achievements,
                });
                Self::ok_text(serde_json::to_string_pretty(&stats).unwrap_or_default())
            }
            "auto_step" => {
                let steps = args
                    .get("steps")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(10)
                    .clamp(1, 100);
                let mut events = Vec::with_capacity(steps as usize);
                for _ in 0..steps {
                    if let Some(best_dir) = self.pick_autopilot_dir() {
                        self.game.queue_direction(best_dir);
                    }
                    let ev = self.game.tick();
                    events.push(ev);
                    if matches!(
                        ev,
                        snake_core::TickEvent::GameOver | snake_core::TickEvent::Ignored
                    ) {
                        break;
                    }
                }
                Self::ok_text(format!(
                    "Autopilot events: {:?}\n\n{}",
                    events,
                    self.game.render_ascii()
                ))
            }
            _ => Self::err_text(format!("Unknown tool: {name}")),
        }
    }

    fn pick_autopilot_dir(&self) -> Option<Direction> {
        let head = self.game.snake.front().copied()?;
        let target = if let Some(b) = self.game.bonus_food {
            b.pos
        } else if let Some(pwr) = self.game.power_up {
            let dist = (head.x - pwr.pos.x).abs() + (head.y - pwr.pos.y).abs();
            if dist <= 6 {
                pwr.pos
            } else {
                self.game.food
            }
        } else {
            self.game.food
        };
        let valid = self.game.valid_directions();
        valid.into_iter().min_by_key(|dir| {
            let (dx, dy) = dir.delta();
            let nx = (head.x + dx).rem_euclid(self.game.config.width);
            let ny = (head.y + dy).rem_euclid(self.game.config.height);
            (nx - target.x).abs() + (ny - target.y).abs()
        })
    }

    fn parse_dir(s: &str) -> Option<Direction> {
        match s.to_ascii_lowercase().as_str() {
            "up" => Some(Direction::Up),
            "down" => Some(Direction::Down),
            "left" => Some(Direction::Left),
            "right" => Some(Direction::Right),
            _ => None,
        }
    }

    fn ok_text(text: impl Into<String>) -> Value {
        json!({
            "content": [{ "type": "text", "text": text.into() }],
            "isError": false
        })
    }

    fn err_text(text: impl Into<String>) -> Value {
        json!({
            "content": [{ "type": "text", "text": text.into() }],
            "isError": true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_tools_list() {
        let mut srv = McpServer::new();
        let init_resp = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
            .unwrap();
        let v: Value = serde_json::from_str(&init_resp).unwrap();
        assert_eq!(v["result"]["serverInfo"]["name"], "retro-snake-mcp");

        let list_resp = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
            .unwrap();
        let lv: Value = serde_json::from_str(&list_resp).unwrap();
        assert!(lv["result"]["tools"].as_array().unwrap().len() >= 5);
    }

    #[test]
    fn mcp_new_game_and_step() {
        let mut srv = McpServer::new();
        let new_resp = srv
            .handle_line(
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"new_game","arguments":{"mode":"wrap","speed":4}}}"#,
            )
            .unwrap();
        let nv: Value = serde_json::from_str(&new_resp).unwrap();
        assert_eq!(nv["result"]["isError"], false);

        let step_resp = srv
            .handle_line(
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"step","arguments":{"direction":"up","steps":2}}}"#,
            )
            .unwrap();
        let sv: Value = serde_json::from_str(&step_resp).unwrap();
        assert_eq!(sv["result"]["isError"], false);
        assert_eq!(srv.game.ticks, 2);
    }

    #[test]
    fn mcp_maze_and_valid_moves() {
        let mut srv = McpServer::new();
        let new_resp = srv
            .handle_line(
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"new_game","arguments":{"maze":"box"}}}"#,
            )
            .unwrap();
        let nv: Value = serde_json::from_str(&new_resp).unwrap();
        assert_eq!(nv["result"]["isError"], false);
        assert!(!srv.game.obstacles.is_empty());

        let moves_resp = srv
            .handle_line(
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_valid_moves","arguments":{}}}"#,
            )
            .unwrap();
        let mv: Value = serde_json::from_str(&moves_resp).unwrap();
        assert_eq!(mv["result"]["isError"], false);
    }

    #[test]
    fn mcp_autopilot_advances_game() {
        let mut srv = McpServer::new();
        srv.handle_line(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"new_game","arguments":{"mode":"wrap"}}}"#,
        );
        let auto_resp = srv
            .handle_line(
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"auto_step","arguments":{"steps":15}}}"#,
            )
            .unwrap();
        let av: Value = serde_json::from_str(&auto_resp).unwrap();
        assert_eq!(av["result"]["isError"], false);
        assert_eq!(srv.game.ticks, 15);
    }

    #[test]
    fn mcp_get_stats_reports_power_up_fields() {
        let mut srv = McpServer::new();
        srv.handle_line(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"new_game","arguments":{}}}"#,
        );
        srv.game.shield_charges = 1;
        let stats_resp = srv
            .handle_line(
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_stats","arguments":{}}}"#,
            )
            .unwrap();
        let sv: Value = serde_json::from_str(&stats_resp).unwrap();
        assert_eq!(sv["result"]["isError"], false);
        let text = sv["result"]["content"][0]["text"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(text).unwrap();
        assert_eq!(parsed["shield_charges"], 1);
        assert_eq!(parsed["power_ups_collected"], 0);
    }
}
