.PHONY: help up down restart dev dev-down build rebuild logs logs-app logs-db shell db-shell migrate seed test clean status backup-db restore-db

PROJECT := my-app
COMPOSE := docker compose -f docker/docker-compose.yml
COMPOSE_DEV := docker compose -f docker/docker-compose.dev.yml

help:
	@echo ""
	@echo "  $(PROJECT) - Docker Commands"
	@echo "  ─────────────────────────────────────"
	@echo "  make up           Start production services"
	@echo "  make down         Stop production services"
	@echo "  make restart      Restart production services"
	@echo "  make dev          Start development environment"
	@echo "  make dev-down     Stop development environment"
	@echo "  make build        Build production image"
	@echo "  make rebuild      Force rebuild production image"
	@echo "  make logs         Tail all service logs"
	@echo "  make logs-app     Tail app logs"
	@echo "  make logs-db      Tail database logs"
	@echo "  make shell        Open shell in app container"
	@echo "  make db-shell     Open shell in database container"
	@echo "  make migrate      Run database migrations"
	@echo "  make seed         Run database seeders"
	@echo "  make test         Run tests in container"
	@echo "  make status       Show container status"
	@echo "  make clean        Remove containers and volumes"
	@echo "  make backup-db    Backup database"
	@echo "  make restore-db   Restore database (FILE=path)"
	@echo ""

up:
	$(COMPOSE) up -d
	@echo "\n  ✓ $(PROJECT) is running at http://localhost\n"

down:
	$(COMPOSE) down

restart:
	$(COMPOSE) restart

dev:
	$(COMPOSE_DEV) up -d
	@echo "\n  ✓ Development environment started"
	@echo "    App:     http://localhost:3000"
	@echo "    Adminer: http://localhost:8080"
	@echo "    MailHog: http://localhost:8025\n"

dev-down:
	$(COMPOSE_DEV) down

build:
	$(COMPOSE) build

rebuild:
	$(COMPOSE) build --no-cache

logs:
	$(COMPOSE) logs -f --tail=100

logs-app:
	$(COMPOSE) logs -f --tail=100 app

logs-db:
	$(COMPOSE) logs -f --tail=100 db

shell:
	docker exec -it $(PROJECT)-app /bin/sh

db-shell:
	docker exec -it $(PROJECT)-db psql -U $${DB_USERNAME:-syntara} -d $${DB_DATABASE:-$(PROJECT)}

migrate:
	docker exec -it $(PROJECT)-app /app/$(PROJECT) db migrate

seed:
	docker exec -it $(PROJECT)-app /app/$(PROJECT) db seed

test:
	$(COMPOSE_DEV) exec app cargo test

status:
	$(COMPOSE) ps

clean:
	$(COMPOSE) down -v --remove-orphans
	$(COMPOSE_DEV) down -v --remove-orphans
	docker system prune -f
	@echo "\n  ✓ Cleaned up containers and volumes\n"

backup-db:
	@mkdir -p backups
	docker exec $(PROJECT)-db pg_dump -U $${DB_USERNAME:-syntara} $${DB_DATABASE:-$(PROJECT)} | gzip > backups/db-$$(date +%Y%m%d_%H%M%S).sql.gz
	@echo "\n  ✓ Database backed up to backups/\n"

restore-db:
ifndef FILE
	$(error FILE is required. Usage: make restore-db FILE=backups/db-xxx.sql.gz)
endif
	gunzip -c $(FILE) | docker exec -i $(PROJECT)-db psql -U $${DB_USERNAME:-syntara} $${DB_DATABASE:-$(PROJECT)}
	@echo "\n  ✓ Database restored from $(FILE)\n"
