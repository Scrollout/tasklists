# Runtime Scenario

* [A failed save shows a message](failed-save-shows-a-message.md) - A generated-input test sends any failed response to the UI failure code and checks that the user gets a message from the catalog.
* [Add a task to a list](add-a-task.md) - A user adds a task on a list page, the API stores it at the end of the list, and the page shows it.
* [Create a list](create-a-list.md) - A user enters a list title on the home page, the API stores the list, and the browser opens the new list page.
* [Forms and task status keep their rules](form-and-status-sequences.md) - Model-based tests drive the title form and the task status control through generated action sequences and compare each step with a small model.
* [Late responses keep the right list](late-responses-keep-the-right-list.md) - A scheduler test delivers list and task responses in every order and checks that the list page shows the last list asked for and each task once.
* [Mark a task done or open](change-task-status.md) - A user changes the status of a task, the API applies the change only for the version the user saw, and the page shows the stored task.
* [Open or reload a list](open-a-list.md) - A user opens a list address or reloads the page, the API returns the list with its tasks in order, and the page shows them.
* [Remembered lists survive any stored data](remembered-lists-survive-any-stored-data.md) - A generated-input test writes any stored value to browser storage and checks that "Your lists" loads, updates, or hides itself without error.
* [Return to your lists](return-to-your-lists.md) - The browser remembers lists the user created or opened and shows them on the home page without any API call.
* [Sweep expired idempotency keys](sweep-idempotency-keys.md) - A background task in the API deletes idempotency keys that are older than the retention time, one batch at a time.
