# Matched to the Rust app: one process per core, 50 database connections in total.
workers Integer(ENV.fetch("WEB_CONCURRENCY", 10))
threads 5, 5
bind "tcp://127.0.0.1:#{ENV.fetch("SINATRA_PORT", 4567)}"
environment "production"
