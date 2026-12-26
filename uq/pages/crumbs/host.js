// What runs a change for the page: one write at a time, under the question its command asks, with
// what it said kept by row. The Settings page (Page.qml) and crumBS's own window (gui/) both use
// it, with `page` the item that holds `ctx`, `notes`, `workingKey` and `workingCommand`.
.import "logic.js" as Logic

function failed(why) {
    return { message: why, manual: [], detail: [], failed: true };
}

/// Runs one write (a confirmed command) for the row `key`, then `done(result)` unless the person
/// cancelled, then `after()`. A cancel changes nothing and shows nothing.
function write(page, key, command, args, done, sectionKey, after) {
    if (page.busy || !page.ctx)
        return;
    var why = Logic.argsProblem(command, args);
    if (why !== "") {
        page.notes = Logic.withNote(page.notes, key, failed(why));
        return;
    }
    page.notes = Logic.withNote(page.notes, key, null);
    if (sectionKey)
        page.notes = Logic.withNote(page.notes, sectionKey, null);
    page.workingKey = key;
    page.workingCommand = command;
    page.ctx.command.run(command, args, function (result) {
        page.workingKey = "";
        page.workingCommand = "";
        if (Logic.isCancelled(result))
            return;
        var note = Logic.outcome(result);
        page.notes = Logic.withNote(page.notes, key, note);
        // A re-read can drop the row (an app that is gone), so the section shows it too.
        if (sectionKey)
            page.notes = Logic.withNote(page.notes, sectionKey, note);
        if (done)
            done(result);
        if (after)
            after(result);
    });
}

/// Runs one write for the uninstall dialog, which shows the answer itself: `done(result)` always
/// follows, a cancel included. Like write(), it holds every other change button.
function runOne(page, key, command, args, done) {
    if (page.busy || !page.ctx)
        return false;
    var why = Logic.argsProblem(command, args);
    if (why !== "") {
        done({ error: why });
        return true;
    }
    page.workingKey = key;
    page.workingCommand = command;
    page.ctx.command.run(command, args, function (result) {
        page.workingKey = "";
        page.workingCommand = "";
        done(result);
    });
    return true;
}

/// Runs settings changes one after another (`steps` from Prefs.categorySteps, or one
/// [command, args] pair), stopping at the first that crumBS refuses; then `done()`. `changed()`
/// follows every step that worked.
function change(page, key, steps, done, changed) {
    if (page.busy || !page.ctx || steps.length === 0)
        return;
    var command = steps[0][0];
    var args = steps[0][1];
    var why = Logic.argsProblem(command, args);
    if (why !== "") {
        page.notes = Logic.withNote(page.notes, key, failed(why));
        return;
    }
    page.notes = Logic.withNote(page.notes, key, null);
    page.workingKey = key;
    page.workingCommand = command;
    page.ctx.command.run(command, args, function (result) {
        page.workingKey = "";
        page.workingCommand = "";
        var env = Logic.envelope(result);
        if (!env.ok) {
            page.notes = Logic.withNote(page.notes, key, Logic.outcome(result));
            if (done)
                done();
            return;
        }
        if (changed)
            changed();
        if (steps.length > 1)
            change(page, key, steps.slice(1), done, changed);
        else if (done)
            done();
    });
}
