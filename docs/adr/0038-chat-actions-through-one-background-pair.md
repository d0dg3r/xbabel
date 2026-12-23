# Chat Actions Run Through One Background Pair, Blocking Providers Behind a Hub Worker

Every chat action the **Hub** asks a **Provider** for runs in the background through one generic pair: the **Hub** starts an action from a closed list (send, mark read, edit, delete, undo delete, reaction, GIF, card action, **ScheduledMessage**, older messages) and gets a ticket. Later it takes the finished actions, each with its ticket and result. A send result carries the **Provider**'s server message id. Teams Org and Personal implement the pair natively on their tokio runtime. Slack, Matrix, Nextcloud Talk and IPC plugins keep their blocking methods and run behind one **Hub**-side wrapper: one background worker per **Account**, which owns the **Provider**, queues actions ahead of reads, keeps **Conversation** order for sends, and answers cheap reads (list, health, latest lines) from its last result. The `ChatProvider` contract still demands no `Send` or `Sync`: only the providers the wrapper takes have to be `Send`. We chose this because the click paths (send, open, mark read) still blocked the window for up to a minute after two responsiveness specs, and a begin / take pair per action would have added about a dozen method pairs to a trait of fifty methods.

## Considered Options

- **A begin / pending / take pair per action**, like the existing inbox and history loads: rejected. About twelve new pairs, each with its own slot and stale rule, and every new action grows the trait again.
- **Background code in each of Slack, Matrix, Talk and IPC**, the way Teams does it: rejected. Four copies of the same worker and slot, four sets of tests, and every new **Provider** starts blocking again.
- **Make `ChatProvider` `Send + Sync` and share one Hub worker for every Provider**: rejected. Teams builds futures that are not `Send` and already runs its own background work; IPC holds a `RefCell`.

## Consequences

- `scripts/check-agent-guardrails.sh` bans direct calls to the blocking chat methods from the **HubController** and UI files; only the action dispatcher, the wrapper and tests call them.
- A **PendingMessage** lives in memory only. The **Hub** sets no timeout of its own on a send, so Retry never races a late success.
- Slack already runs its **Conversation** list and inbox enrichment on a background worker of its own. It hands the wrapper that part as a detached inbox, so a long enrichment never holds back a send; the worker then only checks health for the list refresh.
- A wrapper that is replaced (reauth, Offline restore) stays until its started actions have answered, so a send is not lost with it.
