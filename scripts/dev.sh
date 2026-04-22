#!/bin/bash
# ─── RentManager - Pokretanje lokalno ───
#
# Korišćenje:
#   ./scripts/dev.sh          - pokreni sve servise
#   ./scripts/dev.sh auth     - pokreni samo auth-service
#   ./scripts/dev.sh stop     - zaustavi baze

set -e

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

# Pokreni baze ako nisu pokrenute
start_databases() {
    echo -e "${YELLOW}Pokrećem PostgreSQL baze...${NC}"
    docker-compose -f docker-compose.dev.yml up -d
    echo -e "${GREEN}Baze su pokrenute!${NC}"
    echo ""
    echo "  Auth DB:          localhost:5433/rent_auth"
    echo "  Property DB:      localhost:5434/rent_property"
    echo "  Payments DB:      localhost:5435/rent_payments"
    echo "  Maintenance DB:   localhost:5436/rent_maintenance"
    echo "  Notifications DB: localhost:5437/rent_notifications"
    echo ""
    sleep 2
}

run_service() {
    local service=$1
    echo -e "${GREEN}Pokrećem ${service}...${NC}"
    cd "$service"
    cargo run &
    cd ..
}

case "${1:-all}" in
    stop)
        echo -e "${YELLOW}Zaustavljam baze...${NC}"
        docker-compose -f docker-compose.dev.yml down
        echo -e "${GREEN}Gotovo!${NC}"
        ;;
    all)
        start_databases
        echo -e "${YELLOW}Pokrećem sve servise...${NC}"
        run_service auth-service
        run_service property-service
        run_service payments-service
        run_service maintenance-service
        run_service notification-service
        echo -e "${GREEN}Svi servisi pokrenuti!${NC}"
        echo ""
        echo "  Auth:          http://localhost:8001"
        echo "  Property:      http://localhost:8002"
        echo "  Payments:      http://localhost:8003"
        echo "  Maintenance:   http://localhost:8004"
        echo "  Notifications: http://localhost:8005"
        echo ""
        wait
        ;;
    auth|property|payments|maintenance|notification)
        start_databases
        run_service "${1}-service"
        wait
        ;;
    *)
        echo "Korišćenje: $0 {all|auth|property|payments|maintenance|notification|stop}"
        exit 1
        ;;
esac
