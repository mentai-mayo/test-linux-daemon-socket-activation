.PHONY: deploy start status stop clean

SERVICE_NAME := sock-act-daemon
DAEMON_NAME  := sockactd
SYSTEMD_DIR  := /etc/systemd/system
PWD          := $(shell pwd)

deploy:
	cargo build
	mkdir -p $(SYSTEMD_DIR)
	# serviceファイル内のExecStartのパスを現在の環境の絶対パスに置換して配置
	sed "s|ExecStart=.*|ExecStart=$(PWD)/target/debug/$(DAEMON_NAME)|" $(SERVICE_NAME).service > temp.service
	sudo mv temp.service $(SYSTEMD_DIR)/$(SERVICE_NAME).service
	sudo cp $(SERVICE_NAME).socket $(SYSTEMD_DIR)/
	sudo systemctl daemon-reload
	@echo "[make] Deploy finished."

start:
	sudo systemctl start $(SERVICE_NAME).socket
	@echo "[make] Service-socket activated."

status:
	@echo "=== Socket ==="
	sudo systemctl status $(SERVICE_NAME).socket || true
	@echo "\n=== Service ==="
	sudo systemctl status $(SERVICE_NAME).service || true

test:
	cargo run --bin sock-act-daemon

stop:
	sudo systemctl stop $(SERVICE_NAME).socket || true
	sudo systemctl stop $(SERVICE_NAME).service || true
	@echo "[make] Service-socket deactivated."

clean: stop
	sudo rm -f $(SYSTEMD_DIR)/$(SERVICE_NAME).socket
	sudo rm -f $(SYSTEMD_DIR)/$(SERVICE_NAME).service
	sudo systemctl daemon-reload
	@echo "[make] Cleaned."
