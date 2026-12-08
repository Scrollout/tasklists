# Runtime Scenario

* [A failed save shows a message](failed-save-shows-a-message.md) - A test checks that any failed response gives the user a catalog message.
* [Add a task to a list](add-a-task.md) - The API stores a new task at the end of its list.
* [Create a list](create-a-list.md) - The API stores a new list, and the browser opens its page.
* [Forms and task status keep their rules](form-and-status-sequences.md) - Model-based tests compare the title form and the task status control with a small model.
* [Late responses keep the right list](late-responses-keep-the-right-list.md) - A scheduler test checks the page after responses arrive in any order.
* [Mark a task done or open](change-task-status.md) - The API applies a status change only for the task version the user saw.
* [Open or reload a list](open-a-list.md) - The API returns a list with its tasks in order, and the page shows them.
* [Remembered lists survive any stored data](remembered-lists-survive-any-stored-data.md) - A generated-input test checks that "Your lists" survives any stored value.
* [Return to your lists](return-to-your-lists.md) - The browser remembers lists and shows them on the home page without an API call.
* [Sweep expired idempotency keys](sweep-idempotency-keys.md) - A background task in the API deletes expired idempotency keys in batches.
