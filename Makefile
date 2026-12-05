# offensive-lab 便捷指令
.PHONY: up down build ps logs attacker clean check

up:            ## 起整個 lab
	docker compose up -d --build

build:         ## 只 build
	docker compose build

ps:            ## 看狀態
	docker compose ps

logs:          ## 追 log
	docker compose logs -f --tail=50

attacker:      ## 進攻擊者容器
	docker compose exec attacker bash

down:          ## 停掉（保留 volume）
	docker compose down

clean:         ## 停掉並刪 volume
	docker compose down -v

check:         ## 編譯檢查所有 Rust 元件
	cd vuln-app && cargo check
	cd tools/labkit && cargo check
	cd network/internal-app && cargo check
