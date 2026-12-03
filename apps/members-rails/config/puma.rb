# libpq's GSSAPI probe crashes forked Puma workers on macOS; nothing here uses Kerberos.
ENV["PGGSSENCMODE"] ||= "disable"

# Matched to the other apps: one process per core; workers x THREADS database connections in total.
workers Integer(ENV.fetch("WEB_CONCURRENCY", 10))
threads Integer(ENV.fetch("THREADS", 5)), Integer(ENV.fetch("THREADS", 5))
bind "tcp://127.0.0.1:#{ENV.fetch("RAILS_PORT", 3000)}"
environment ENV.fetch("RAILS_ENV", "production")
# Puma closes a keep-alive connection after 999 requests by default; hyper never does.
max_keep_alive Float::INFINITY
