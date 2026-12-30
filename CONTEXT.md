# Forge

Forge accepts background work from clients and runs it, retrying on failure, until it succeeds or gives up.

## Language

**Job**:
One unit of work submitted by a client. A **Job** has zero or more **Attempts**.
_Avoid_: Task, message

**Job type**:
The kind of work a **Job** asks for, such as `document.generate`. Every **Job** has exactly one.
_Avoid_: Queue, topic, job name

**Handler**:
The code that does the work of one **Job type**. It also sets how long an **Attempt** may take and how long to wait between retries.
_Avoid_: Processor, consumer

**Idempotency key**:
A client-chosen label for one submission. Submitting again with the same key returns the **Job** it already created instead of a new one.
_Avoid_: Request id, deduplication key

**Due**:
Describes a Pending or Retrying **Job** whose scheduled time has arrived, so a worker may start it.
_Avoid_: Ready, available, eligible

**Priority**:
How urgent a **Job** is: Low, Normal, High or Critical. A **Due** **Job** of higher priority always starts first, so a lower one may wait indefinitely.
_Avoid_: Weight, rank

**Attempt**:
One started execution of a **Job**, whether it finishes or is lost to a crash. Attempts are numbered from 1.
_Avoid_: Run, try, execution

**Retry limit**:
How many further **Attempts** Forge may start on its own after the first one fails. A **Job** with a limit of 3 gets at most 4 automatic **Attempts**.
_Avoid_: Max attempts

**Automatic retry**:
An **Attempt** Forge starts on its own after an earlier one failed or was lost. Stops once the **Retry limit** is used up.

**Manual retry**:
A client's request to run a Failed **Job** again. Always grants one **Attempt**, even when the **Retry limit** is used up.
_Avoid_: Requeue, restart

**Terminal**:
Describes a **Job** that Forge will not touch again on its own: Completed, Failed or Cancelled. Only a Failed **Job** can leave this state, through a **Manual retry**.
_Avoid_: Final, done

**Cancellation request**:
A client's request to stop a **Job**. A Pending or Retrying **Job** is Cancelled at once; a Running one stays Running until its current **Attempt** ends.
_Avoid_: Abort, kill

**Grace period**:
The time a **Handler** gets to stop by itself after being told to. After it, Forge stops waiting and ends the **Attempt**.
_Avoid_: Drain time

**Lease**:
A worker's time-limited claim on a Running **Job**, renewed for as long as the worker is working on it.
_Avoid_: Lock, reservation

**Lost**:
Describes an **Attempt** whose **Lease** expired before any outcome was recorded. Any result that arrives later is ignored.
_Avoid_: Orphaned, stale

**Interrupted**:
Describes an **Attempt** that Forge itself stopped in order to shut down. Its **Job** runs again even when the **Retry limit** is used up, unless there is a **Cancellation request**.
_Avoid_: Lost (that is when nobody knows what happened)

## Example dialogue

> **Dev:** The process crashed halfway through a **Job**. Does that count as an **Attempt**?
> **Domain expert:** Yes. It started, so it counts, even though we never saw a result.
> **Dev:** So with a **retry limit** of 3 and one crash, how many are left?
> **Domain expert:** Three. The crash was the first **Attempt**.

> **Dev:** All four **Attempts** failed and the client asks for a **manual retry**. Do they get four more?
> **Domain expert:** No, one. If it fails too, the **Job** is Failed again and they can ask again.

> **Dev:** The client cancelled a Running **Job**, but it shows as Completed. Is that a bug?
> **Domain expert:** No. A **cancellation request** asks the work to stop. This one finished first, so we report what happened.

## Flagged ambiguities

- "Attempts" was used for both started and completed executions. Resolved: it counts started ones, including those lost to a crash.
- "Terminal" was used for Failed, which can still be retried. Resolved: terminal means Forge will not act on its own, not that nothing can.
- "Cancelled" could mean asked to stop or actually stopped. Resolved: Cancelled means stopped; asking is a **cancellation request**.
