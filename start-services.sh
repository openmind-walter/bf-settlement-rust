kubectl port-forward -n dev svc/dev-bf-rest 8080:8080 &
kubectl port-forward -n dev svc/dev-api-internal 8081:8080 &
kubectl port-forward -n dev svc/dev-feed-rust 8082:8080 &
sleep 5
