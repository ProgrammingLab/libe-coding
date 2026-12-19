def setup_enemy()->tuple[float, float]:
    return rand_regular() * screen_width(), rand_regular() * screen_height()

# return (new_enemy_x, new_enemy_y, new_player_hp)
def update_enemy(player_x: float, player_y: float, player_hp: int, enemy_x: float, enemy_y: float)->tuple[float, float, int]:
    SPEED: float = 500.0
    dx: float = player_x - enemy_x
    dy: float = player_y - enemy_y
    dt: float = get_frame_time()

    if sqrt(dx**2 + dy**2) < 10.0:
        player_hp -= 1

    if abs(dx) > abs(dy):
        if dx > 0:
            enemy_x += SPEED * dt
        else:
            enemy_x -= SPEED * dt
    else:
        if dy > 0:
            enemy_y += SPEED * dt
        else:
            enemy_y -= SPEED * dt
    return enemy_x, enemy_y, player_hp
    
def draw_enemy(enemy_x, enemy_y) -> None:
    draw_circle(enemy_x, enemy_y, 50.0, MAGENTA)

