# Matched to the Rust app: one process per core; workers x THREADS database connections in total.
workers Integer(ENV.fetch("WEB_CONCURRENCY", 10))
threads Integer(ENV.fetch("THREADS", 5)), Integer(ENV.fetch("THREADS", 5))
bind "tcp://127.0.0.1:#{ENV.fetch("SINATRA_PORT", 4567)}"
environment "production"
# Puma closes a keep-alive connection after 999 requests by default; hyper never does.
max_keep_alive Float::INFINITY
