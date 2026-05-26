/* Threads and message queue — static objects require C macros; Rust entry
 * points are linked via extern "C" declarations in lib.rs.
 */
#include <zephyr/kernel.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day8, LOG_LEVEL_INF);

K_MSGQ_DEFINE(counter_queue, sizeof(int), 10, 4);

/* Forward declarations of Rust functions */
extern void rust_producer(void *a, void *b, void *c);
extern void rust_consumer(void *a, void *b, void *c);

K_THREAD_DEFINE(producer, 1024, rust_producer, NULL, NULL, NULL, 5, 0, 0);
K_THREAD_DEFINE(consumer, 1024, rust_consumer, NULL, NULL, NULL, 5, 0, 0);
