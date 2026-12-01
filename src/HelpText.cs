using System;
using System.Collections.Generic;

namespace EchoGit2
{
    /// <summary>All guide text. Short sentences, everyday comparisons, no jargon without a translation.</summary>
    internal static class HelpText
    {
        private static HelpChapter Ch(List<HelpChapter> list, int number, string title, string caption, HelpVisualKind visual)
        {
            HelpChapter c = new HelpChapter();
            c.Number = number;
            c.Title = title;
            c.Caption = caption;
            c.Visual = visual;
            list.Add(c);
            return c;
        }

        private static void H1(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Heading1, text)); }
        private static void H2(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Heading2, text)); }
        private static void P(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Body, text)); }
        private static void M(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Muted, text)); }
        private static void Bul(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Bullet, text)); }
        private static void Code(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Code, text)); }
        private static void Note(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Note, text)); }
        private static void Warn(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Warning, text)); }
        private static void Think(HelpChapter c, string text) { c.Blocks.Add(new HelpBlock(HelpStyle.Think, text)); }

        public static List<HelpChapter> English()
        {
            List<HelpChapter> list = new List<HelpChapter>();
            HelpChapter c;

            c = Ch(list, 0, "What the fuck is Git?",
                "Git is a save button for a folder.\nA commit is a photo of the folder.\nHistory is the photo album.",
                HelpVisualKind.SaveGame);
            H1(c, "Git is a save button for a folder.");
            P(c, "You know how a game lets you save before a boss fight? Git does that for a folder of files.");
            Bul(c, "When you save, Git remembers exactly what every file looked like. That saved moment is called a commit.");
            Bul(c, "If you break something later, you can go back to an older save.");
            Bul(c, "If several people work on the same folder, Git helps combine their changes. When two people change the same line, Git stops and asks you what to keep.");
            Bul(c, "Git is not GitHub. Git is the program on your computer. GitHub is a website that keeps a copy.");
            Bul(c, "The folder Git watches is called a repository, or repo for short.");
            Think(c, "A commit is a photo of your folder. The history is the photo album. Staging is the table where you arrange things before the photo.");
            P(c, "You do not need to understand everything today. Use the chapter list on the left. Chapter 1 explains the four boxes that make Git easy.");

            c = Ch(list, 1, "Four places",
                "Working folder -> Staging -> History -> GitHub.\nLearn these four boxes and most of Git stops being scary.",
                HelpVisualKind.FourPlaces);
            H1(c, "Git has four places. That is the whole trick.");
            Bul(c, "1. Working folder - the files you can see and edit. Think of it as your desk.");
            Bul(c, "2. Staging area (also called the index) - a waiting room. You put files here for the next commit.");
            Bul(c, "3. Local history - the photo album stored in the hidden .git folder on your computer.");
            Bul(c, "4. Remote - a copy on GitHub or another server. Think of it as a safe copy in the cloud.");
            P(c, "EchoGit2 shows them like this: Changes means working folder versus waiting room. Staged means waiting room versus the last photo (HEAD).");
            Note(c, "A file can appear in both lists. That is normal: the waiting room holds one version, and the working folder holds a newer version.");
            Think(c, "Stage means put the file in the waiting room. Commit means take the photo of the waiting room. Push means send the photo album to GitHub.");

            c = Ch(list, 2, "The everyday loop",
                "Pull -> change -> look -> stage -> commit -> push.\nThat is the whole job on a normal day.",
                HelpVisualKind.Loop);
            H1(c, "The everyday loop");
            P(c, "Do this every day. You can ignore everything else until you need it.");
            Bul(c, "1. Pull - get the newest copy from the server before you start.");
            Bul(c, "2. Change files.");
            Bul(c, "3. Look at the diff - the colored lines show exactly what changed.");
            Bul(c, "4. Stage all - put the changes in the waiting room.");
            Bul(c, "5. Write a short message and press Commit - take the photo.");
            Bul(c, "6. Push - send the new photos to GitHub.");
            Code(c, "git pull\ngit add -A\ngit commit -m \"Short note\"\ngit push");
            Think(c, "If you remember only one line: Pull, change, Stage all, Commit, Push.");

            c = Ch(list, 3, "What M, A, D mean",
                "M modified, A added, D deleted, R renamed,\nU means conflict, ? means Git does not know the file yet.",
                HelpVisualKind.Badges);
            H1(c, "The little colored letters");
            Bul(c, "M = modified. The file was already in Git and its content changed.");
            Bul(c, "A = added. A new file was put in the waiting room.");
            Bul(c, "D = deleted. The file was removed.");
            Bul(c, "R = renamed. Git noticed that the file got a new name.");
            Bul(c, "U = unmerged. There is a conflict. Go to chapter 7.");
            Bul(c, "? = untracked. A new file that Git does not know yet. Stage it.");
            P(c, "Rows in Staged are already in the waiting room. Rows in Changes are still only on your desk.");
            Think(c, "The letter is not an error. It is a label that says what happened to the file.");

            c = Ch(list, 4, "Staging: waiting room",
                "Stage puts files in the waiting room.\nCommit takes the photo. Unstage just takes a file out again.",
                HelpVisualKind.Staging);
            H1(c, "Staging is a waiting room, not a save");
            P(c, "Staging does not save anything forever. It only chooses what will go into the next commit.");
            Bul(c, "Stage - put this file in the waiting room.");
            Bul(c, "Stage all - put every change in the waiting room (git add -A).");
            Bul(c, "Unstage - take the file out of the waiting room. The file itself stays on disk.");
            Bul(c, "Discard - throw the file's changes in the trash and restore the old version. This cannot be undone.");
            Note(c, "Why did my file disappear after Stage all? If the waiting room is exactly the same as the last photo (HEAD), Git has nothing new to save and hides the file. This is normal, especially after resolving a conflict with Accept current. See chapter 7 and question 1 in chapter 12.");
            Think(c, "Stage does not take a photo. It only arranges the table before the photo.");

            c = Ch(list, 5, "Commits: save points",
                "A commit is a save point with a message.\nHistory is the line of save points.",
                HelpVisualKind.Timeline);
            H1(c, "A commit is a save point with a note");
            P(c, "A commit takes everything in the waiting room and stores it as one saved moment in history. Only staged files go in.");
            Bul(c, "Write a short message: \"Fix login error\", not \"stuff\".");
            Bul(c, "You can add details on a second line after a blank line.");
            Bul(c, "Amend last commit replaces the last save. Use it only before you push.");
            Bul(c, "Ctrl+Enter is the fast way to commit.");
            Warn(c, "Do not amend a commit that other people already pulled. You would rewrite shared history.");
            Think(c, "A commit is a photo. The message is what you write on the back of the photo.");

            c = Ch(list, 6, "Branches",
                "A branch is a parallel line of save points.\nmain is usually the normal line.",
                HelpVisualKind.Branches);
            H1(c, "Branches are parallel lines of history");
            P(c, "A branch lets you try something without breaking the normal line. The normal line is usually called main or master.");
            Bul(c, "Switch branch - change which line you are on.");
            Bul(c, "New branch - start a new line at the current save point.");
            Bul(c, "Merge - combine another line into yours.");
            Bul(c, "If both lines changed different files, Git combines them silently.");
            Bul(c, "If both changed the same line, you get a conflict. That is chapter 7.");
            Think(c, "A branch is a copy of the photo album where you can draw without touching the original.");

            c = Ch(list, 7, "Conflicts",
                "Two arrows hit the same line.\nGit stops and asks which version to keep.",
                HelpVisualKind.Conflict);
            H1(c, "A conflict means Git needs a human");
            P(c, "Two branches changed the same line, or one side deleted a file that the other side changed. Git does not guess. It writes markers and stops.");
            Code(c, "<<<<<<< HEAD\nyour line\n=======\ntheir line\n>>>>>>> feature");
            Bul(c, "Accept current keeps your line (blue).");
            Bul(c, "Accept incoming keeps their line (red).");
            Bul(c, "Keep both puts both lines one after another.");
            Bul(c, "Or edit the text yourself and delete every marker line.");
            Bul(c, "Press Ctrl+S. The file is saved and staged.");
            Bul(c, "After all conflicts are resolved, commit the merge.");
            Bul(c, "Abort everything with git merge --abort, git rebase --abort or git cherry-pick --abort.");
            Note(c, "VERY IMPORTANT: If you choose Accept current and the result is identical to HEAD, the file disappears from both lists. It is not lost. Git has nothing new to save. The merge is still in progress. Commit once to finish it. git status will say: All conflicts fixed but you are still merging.");
            Think(c, "A conflict is not a crash. It is Git saying: I cannot choose for you.");

            c = Ch(list, 8, "GitHub and the remote",
                "Your computer and GitHub hold copies.\nFetch checks, Pull takes, Push sends.",
                HelpVisualKind.Remote);
            H1(c, "GitHub is a copy in the cloud");
            P(c, "Git on your computer and GitHub on the internet are two copies of the same album. They do not update by magic.");
            Bul(c, "Fetch - check whether GitHub has new photos. It does not change your files.");
            Bul(c, "Pull - fetch and add the new photos to your album.");
            Bul(c, "Push - send your new photos to GitHub.");
            Bul(c, "Ahead and behind show how many commits each side is missing.");
            Bul(c, "If push is rejected, pull first, resolve conflicts if any, then push again.");
            Bul(c, "The first push sets the upstream, so later pushes know where to go.");
            Warn(c, "Do not use force push on a shared branch. It can erase other people's work.");
            Think(c, "Fetch is looking in the mailbox. Pull is taking the letters out. Push is mailing your letters.");

            c = Ch(list, 9, "Undo",
                "Unstage = take out of the box. Discard = shred.\nRevert = safe undo. Reflog = rescue.",
                HelpVisualKind.Rewind);
            H1(c, "Undo buttons, from safe to dangerous");
            Bul(c, "Unstage - remove from the waiting room. The file stays on disk.");
            Bul(c, "Discard - restore the old version and lose the changes. This cannot be undone.");
            Bul(c, "git revert <hash> - safe undo for a commit that was already pushed. It creates a new commit.");
            Bul(c, "git reset --soft HEAD~1 - unmake the last commit but keep the changes staged.");
            Bul(c, "git reset --hard - throw away the commit and all changes. A flamethrower. Be careful.");
            Bul(c, "git reflog - shows where you have been. It can rescue a lost commit.");
            Bul(c, "git stash - put temporary changes in a drawer; git stash pop takes them back.");
            Warn(c, "Discard, reset --hard and clean -fd delete work that was never committed. Git cannot bring that back.");
            Think(c, "Reflog is the security camera. It remembers the last saves even when a branch is gone.");

            c = Ch(list, 10, "The console",
                "The console is a real command line.\nYou can ignore it and use only buttons.",
                HelpVisualKind.Console);
            H1(c, "The console is optional");
            P(c, "The Console tab is a real command line in your repository folder. You can ignore it forever and use only buttons. When you copy a command from the internet, paste it there.");
            Code(c, "git status\ngit log --oneline --graph --all\ngit diff\ngit add -p\ngit stash\ngit reflog");
            Bul(c, "Enter runs a command or sends input to a running command.");
            Bul(c, "Ctrl+C or Stop cancels a running command.");
            Bul(c, "Up and Down recall old commands.");
            Bul(c, "The Changes list refreshes when a command ends.");
            Warn(c, "Read a command before pressing Enter. Commands with reset --hard, clean or force can delete work.");

            c = Ch(list, 11, "Keyboard shortcuts",
                "F1, Ctrl+Enter, F5, Ctrl+O.\nThese four are enough for most days.",
                HelpVisualKind.Keys);
            H1(c, "Shortcuts worth remembering");
            Bul(c, "Ctrl+O - open a repository.");
            Bul(c, "F1 - open this guide.");
            Bul(c, "F5 - refresh everything.");
            Bul(c, "Ctrl+Enter - commit.");
            Bul(c, "Ctrl+1 / Ctrl+2 / Ctrl+3 - Diff / History / Console tab.");
            Bul(c, "Ctrl+L - jump to the console input.");
            Bul(c, "Esc - close a window.");
            P(c, "That is enough. You do not need the rest.");

            c = Ch(list, 12, "Problems and answers",
                "When something looks wrong, read the answer\nbefore clicking a scary button.",
                HelpVisualKind.Question);
            H1(c, "Problems and plain answers");
            H2(c, "I resolved a conflict and the file vanished. Where is it?");
            P(c, "If you used Accept current, the result is exactly what HEAD already had. Git has nothing new to save, so it hides the file. The merge is still open. Commit once to finish the merge. This is normal Git behaviour, not a lost file.");
            H2(c, "Git says \"Nothing to commit\"");
            P(c, "Nothing is in the waiting room, or the waiting room matches the last photo. Check the Staged group and run git diff --cached.");
            H2(c, "Push was rejected");
            P(c, "GitHub has commits you do not have. Pull first (git pull --rebase is usually cleanest), fix conflicts, then push.");
            H2(c, "I am in detached HEAD");
            P(c, "You are standing on an old photo, not on a branch. Create a branch now: git switch -c my-work.");
            H2(c, "I closed the window and my changes are gone");
            P(c, "Changes that were never committed or stashed are not in Git. Check the working folder and the Recycle Bin. This is why you commit often.");
            H2(c, "There are warnings about LF and CRLF");
            P(c, "Windows and Linux use different line endings. On Windows, git config --global core.autocrlf true is a common setting. Ignore the warning if the diff has no real changes.");

            c = Ch(list, 13, "Safety rules",
                "Commit often. Pull before push.\nNever force-push a shared branch.",
                HelpVisualKind.Shield);
            H1(c, "Safety rules for humans");
            Bul(c, "Small commits are easy to understand and easy to undo.");
            Bul(c, "Pull before push.");
            Bul(c, "Do not force-push a shared branch.");
            Bul(c, "Read commands that contain reset --hard, clean, force or rm.");
            Bul(c, "Commit or stash before switching branches.");
            Bul(c, "If something looks scary, stop and read this guide before clicking.");
            Bul(c, "A backup of important files is always a good idea. Git is not magic.");

            c = Ch(list, 14, "Commands: setup & look",
                "Green block = type this in the Console tab.\nBullet = what each line does.",
                HelpVisualKind.Command);
            H1(c, "Command reference: setup and looking around");
            P(c, "This is the dictionary part of the guide. Use the Console tab: paste a command, read it, press Enter. Text in <angle brackets> is a placeholder: replace it with your own file, branch, name or hash.");
            Note(c, "You do not need to remember any of this. Find the task, copy the command, read the explanation first. When in doubt, run git status.");
            H2(c, "First-time setup");
            Code(c, "git --version\ngit config --global user.name \"Your Name\"\ngit config --global user.email \"you@example.com\"\ngit config --global core.autocrlf true\ngit config --global init.defaultBranch main\ngit config --global core.editor \"notepad\"\ngit config --global alias.st status\ngit config --list");
            Bul(c, "git --version - shows which Git version is installed.");
            Bul(c, "git config --global user.name ... - the name written on every commit you make.");
            Bul(c, "git config --global user.email ... - the email written on every commit. Use the same email as on GitHub.");
            Bul(c, "git config --global core.autocrlf true - a sensible line-ending setting on Windows. It stops most LF/CRLF noise.");
            Bul(c, "git config --global init.defaultBranch main - new repositories start on a branch called main.");
            Bul(c, "git config --global core.editor \"notepad\" - the editor Git opens for long commit messages.");
            Bul(c, "git config --global alias.st status - creates a shortcut: git st now means git status.");
            Bul(c, "git config --list - prints all settings. Add --global for your user settings, --local inside a repo for that repo only.");
            Bul(c, "git config --global --unset <key> - removes one setting. git config --global --edit opens them in an editor.");

            H2(c, "Start or copy a repository");
            Code(c, "git init\ngit init my-project\ngit clone <url>\ngit clone <url> my-folder\ngit clone --depth 1 <url>\ngit clone --branch <name> <url>\ngit help <command>\ngit help -a\ngit help -g");
            Bul(c, "git init - turns the current folder into a repository. It creates the hidden .git folder.");
            Bul(c, "git init my-project - creates a new folder and makes it a repository.");
            Bul(c, "git clone <url> - downloads a full copy of a repository, including its history, into a new folder.");
            Bul(c, "git clone <url> my-folder - the same, but puts it in a folder with the name you choose.");
            Bul(c, "git clone --depth 1 <url> - a shallow clone: only the newest commit. Faster, but no old history.");
            Bul(c, "git clone --branch <name> <url> - clones and checks out the branch you name.");
            Bul(c, "git help <command> - opens the full manual for one command.");
            Bul(c, "git help -a - lists every command Git knows.");
            Bul(c, "git help -g - lists the guide topics, such as revisions or glossary.");

            H2(c, "Status, log and show");
            Code(c, "git status\ngit status -s\ngit status -sb\ngit log\ngit log --oneline\ngit log --oneline --graph --all --decorate\ngit log -5\ngit log --stat\ngit log -p\ngit log --follow <file>\ngit log --author=\"Name\"\ngit log --since=\"2026-01-01\"\ngit show <hash>\ngit show <hash>:<file>");
            Bul(c, "git status - what is changed, what is staged, which branch you are on, and whether a merge is in progress.");
            Bul(c, "git status -s - the short form: two letters per file. The first letter is the staged side, the second is the working side.");
            Bul(c, "git status -sb - short form plus the branch name and ahead/behind counts.");
            Bul(c, "git log - the history of commits, newest first, with hash, author, date and message.");
            Bul(c, "git log --oneline - one compact line per commit.");
            Bul(c, "git log --oneline --graph --all --decorate - the picture view: branches, merges and tags. The best history command.");
            Bul(c, "git log -5 - only the last five commits. Change the number as needed.");
            Bul(c, "git log --stat - shows which files each commit touched and how many lines changed.");
            Bul(c, "git log -p - shows the full patch (diff) of every commit. Long but complete.");
            Bul(c, "git log --follow <file> - history of one file, even if it was renamed.");
            Bul(c, "git log --author=\"Name\" - only commits by that author. --since and --until filter by date.");
            Bul(c, "git show <hash> - everything about one commit: message, author, diff.");
            Bul(c, "git show <hash>:<file> - the contents of a file at that commit, without changing your files.");
            Bul(c, "git show --stat <hash> - a short summary of one commit instead of the full diff.");

            H2(c, "Compare changes with diff");
            Code(c, "git diff\ngit diff --staged\ngit diff --cached\ngit diff HEAD\ngit diff <branch1>..<branch2>\ngit diff --stat\ngit diff --name-only\ngit diff --word-diff\ngit diff -- <file>");
            Bul(c, "git diff - working folder versus the staging area: what is not staged yet.");
            Bul(c, "git diff --staged (or --cached) - staging area versus the last commit: what the next commit will add.");
            Bul(c, "git diff HEAD - working folder and staging together versus the last commit: every uncommitted change.");
            Bul(c, "git diff <branch1>..<branch2> - what is different between two branches. Add --stat for a summary.");
            Bul(c, "git diff --stat - only file names and line counts, no colored lines.");
            Bul(c, "git diff --name-only - only the names of changed files. Good for scripts.");
            Bul(c, "git diff --word-diff - highlights changed words instead of whole lines.");
            Bul(c, "git diff -- <file> - limits the diff to one file or folder.");

            H2(c, "Find things");
            Code(c, "git blame <file>\ngit blame -L 10,30 <file>\ngit grep -n \"text\"\ngit grep --cached \"text\"\ngit log -S \"text\"\ngit log -G \"regex\"\ngit shortlog -sn\ngit describe --tags\ngit rev-parse HEAD\ngit rev-parse --abbrev-ref HEAD\ngit ls-files\ngit check-ignore -v <file>");
            Bul(c, "git blame <file> - shows which commit and author last changed each line.");
            Bul(c, "git blame -L 10,30 <file> - the same, but only lines 10 to 30.");
            Bul(c, "git grep -n \"text\" - searches the tracked files and prints line numbers.");
            Bul(c, "git grep --cached \"text\" - searches what is staged, not the working folder.");
            Bul(c, "git log -S \"text\" - finds commits that added or removed that exact text.");
            Bul(c, "git log -G \"regex\" - finds commits whose diff matches a regular expression.");
            Bul(c, "git shortlog -sn - commit counts per author, biggest first.");
            Bul(c, "git describe --tags - the nearest tag plus commits since it, useful as a version name.");
            Bul(c, "git rev-parse HEAD - the full hash of the current commit.");
            Bul(c, "git rev-parse --abbrev-ref HEAD - the current branch name.");
            Bul(c, "git ls-files - every file Git is tracking.");
            Bul(c, "git check-ignore -v <file> - explains which .gitignore rule ignores a file.");

            c = Ch(list, 15, "Commands: files & undo",
                "Add, restore, commit, revert, reset, stash.\nThe commands that change files and history.",
                HelpVisualKind.Command);
            H1(c, "Command reference: files, commits and undo");
            P(c, "These are the commands behind the Stage, Commit, Discard and Undo buttons. Read the warnings: a few of them really do throw work away.");
            H2(c, "Stage, unstage, discard");
            Code(c, "git add <file>\ngit add .\ngit add -A\ngit add -u\ngit add -p\ngit add -N <file>\ngit restore --staged <file>\ngit reset HEAD <file>\ngit restore <file>\ngit checkout -- <file>\ngit restore --source=<hash> <file>\ngit rm <file>\ngit rm --cached <file>\ngit mv <old> <new>");
            Bul(c, "git add <file> - puts that file's current content into the staging area (the waiting room).");
            Bul(c, "git add . - stages new and changed files under the current folder, but not deletions above it.");
            Bul(c, "git add -A - stages everything: new, changed and deleted files. The usual Stage all.");
            Bul(c, "git add -u - stages only changes to files Git already knows: modified and deleted, no new files.");
            Bul(c, "git add -p - asks piece by piece which hunks to stage. Slower, but makes clean commits.");
            Bul(c, "git add -N <file> - records that a new file exists without staging its content yet.");
            Bul(c, "git restore --staged <file> - takes the file out of the waiting room. The file itself is untouched. This is Unstage.");
            Bul(c, "git reset HEAD <file> - the older way to unstage. Same effect, but keep using restore for new Git.");
            Bul(c, "git restore <file> - throws away unstaged changes and restores the last committed version. This is Discard. Cannot be undone.");
            Bul(c, "git checkout -- <file> - the older spelling of Discard.");
            Bul(c, "git restore --source=<hash> <file> - brings one file back from an older commit, without moving the branch.");
            Bul(c, "git rm <file> - deletes the file from disk and stages the deletion.");
            Bul(c, "git rm --cached <file> - stops tracking the file but keeps it on disk. Useful when it was committed by mistake.");
            Bul(c, "git mv <old> <new> - renames or moves a file and stages the rename.");

            H2(c, "Commit");
            Code(c, "git commit -m \"message\"\ngit commit\ngit commit -am \"message\"\ngit commit --amend\ngit commit --amend --no-edit\ngit commit --allow-empty -m \"message\"\ngit commit --fixup <hash>\ngit commit -v");
            Bul(c, "git commit -m \"message\" - takes a photo of the staging area with a one-line message.");
            Bul(c, "git commit - the same, but opens the editor for a longer message. First line is the title, then a blank line, then details.");
            Bul(c, "git commit -am \"message\" - stages tracked changes and commits in one step. New files are not included.");
            Bul(c, "git commit --amend - replaces the last commit with a new one. Use it to fix the message or add a forgotten file.");
            Bul(c, "git commit --amend --no-edit - amends but keeps the old message. Handy after staging a forgotten file.");
            Bul(c, "git commit --allow-empty -m \"message\" - creates a commit with no changes. Rare, but useful as a marker.");
            Bul(c, "git commit --fixup <hash> - marks this commit as a fix for an older one, for later interactive rebase.");
            Bul(c, "git commit -v - shows the diff in the editor while you write the message. Helps you describe what changed.");
            Warn(c, "Only amend a commit that you have not pushed yet. Amending shared history forces everyone else to repair their copy.");

            H2(c, "Undo and rescue");
            Code(c, "git revert <hash>\ngit revert --no-commit <hash>\ngit revert --abort\ngit reset --soft HEAD~1\ngit reset HEAD~1\ngit reset --hard HEAD~1\ngit reflog\ngit reset --hard <hash>\ngit clean -n\ngit clean -fd\ngit clean -fdx\ngit stash\ngit stash push -m \"note\"\ngit stash list\ngit stash pop\ngit stash apply\ngit stash drop\ngit stash clear\ngit stash branch <name>");
            Bul(c, "git revert <hash> - makes a new commit that undoes an old one. The safe undo for commits that were already pushed.");
            Bul(c, "git revert --no-commit <hash> - prepares the undo but lets you edit and commit it yourself. Several reverts can go into one commit.");
            Bul(c, "git revert --abort - cancels a revert that hit a conflict.");
            Bul(c, "git reset --soft HEAD~1 - removes the last commit but keeps all its changes staged. Good for redoing a commit.");
            Bul(c, "git reset HEAD~1 - removes the last commit and unstages its changes, but keeps the files. The default mixed reset.");
            Bul(c, "git reset --hard HEAD~1 - removes the last commit and deletes its changes. Dangerous: uncommitted work in the way is lost.");
            Bul(c, "git reflog - the security camera: every place HEAD has been, including commits that no branch points to.");
            Bul(c, "git reset --hard <hash> - jumps back to that save. Use a hash found in the reflog to rescue a lost commit.");
            Bul(c, "git clean -n - shows which untracked files and folders clean would delete. Always run this first.");
            Bul(c, "git clean -fd - deletes untracked files and folders. They were never in Git, so Git cannot bring them back.");
            Bul(c, "git clean -fdx - the same, and also deletes ignored files such as build output. Even more destructive.");
            Bul(c, "git stash - puts uncommitted changes in a drawer and gives you a clean working folder.");
            Bul(c, "git stash push -m \"note\" - the same with a label, so you can tell stashes apart.");
            Bul(c, "git stash list - shows the drawer: every saved stash with a number.");
            Bul(c, "git stash pop - takes the newest stash back and removes it from the drawer.");
            Bul(c, "git stash apply - takes a stash back but keeps a copy in the drawer. Apply by name: git stash apply stash@{2}.");
            Bul(c, "git stash drop - deletes one stash from the drawer. git stash clear deletes all of them.");
            Bul(c, "git stash branch <name> - creates a branch from where the stash was made and applies it there. Good when pop conflicts.");
            Warn(c, "Discard, reset --hard and clean delete work that was never committed. Check three times. Git cannot recover what it never saw.");

            c = Ch(list, 16, "Commands: branches & remote",
                "Branch, switch, merge, rebase, fetch, pull, push.\nThe commands that move work between people.",
                HelpVisualKind.Command);
            H1(c, "Command reference: branches, merges and remotes");
            P(c, "These commands decide which line of history you are on and how copies travel between your computer and GitHub.");
            H2(c, "Branches");
            Code(c, "git branch\ngit branch -a\ngit branch -vv\ngit branch <name>\ngit branch <name> <start>\ngit branch -d <name>\ngit branch -D <name>\ngit branch -m <new>\ngit branch -m <old> <new>\ngit switch <name>\ngit switch -c <name>\ngit switch -C <name>\ngit switch -\ngit checkout <name>\ngit checkout -b <name>");
            Bul(c, "git branch - lists local branches. The current one has a star.");
            Bul(c, "git branch -a - lists local and remote branches.");
            Bul(c, "git branch -vv - lists branches with their upstream and last commit. Shows who is ahead or behind.");
            Bul(c, "git branch <name> - creates a branch at the current commit but does not switch to it.");
            Bul(c, "git branch <name> <start> - creates a branch at another commit or branch.");
            Bul(c, "git branch -d <name> - deletes a branch that is already merged. Git refuses if it would lose commits.");
            Bul(c, "git branch -D <name> - force-deletes a branch even if it has unmerged commits. Check twice.");
            Bul(c, "git branch -m <new> - renames the current branch. git branch -m <old> <new> renames another one.");
            Bul(c, "git switch <name> - moves to an existing branch. This is the modern command.");
            Bul(c, "git switch -c <name> - creates a branch and moves to it in one step.");
            Bul(c, "git switch -C <name> - creates it or resets an existing branch to the current commit. Forceful.");
            Bul(c, "git switch - - jumps back to the previous branch. Very handy.");
            Bul(c, "git checkout <name> - the older way to switch branches. Still works everywhere.");
            Bul(c, "git checkout -b <name> - the older way to create and switch.");

            H2(c, "Merge, rebase, cherry-pick");
            Code(c, "git merge <branch>\ngit merge --no-ff <branch>\ngit merge --squash <branch>\ngit merge --abort\ngit merge --continue\ngit rebase <branch>\ngit rebase -i HEAD~3\ngit rebase --continue\ngit rebase --skip\ngit rebase --abort\ngit cherry-pick <hash>\ngit cherry-pick <hash1>..<hash2>\ngit cherry-pick --continue\ngit cherry-pick --abort");
            Bul(c, "git merge <branch> - brings another branch into the current one. If the same line changed on both sides, you get a conflict.");
            Bul(c, "git merge --no-ff <branch> - always creates a merge commit, even when a fast-forward was possible. Keeps the branch shape visible.");
            Bul(c, "git merge --squash <branch> - puts the other branch's changes into the staging area as one set, without a merge commit.");
            Bul(c, "git merge --abort - cancels a merge and puts everything back. Use it when a conflict feels too messy.");
            Bul(c, "git merge --continue - finishes a merge after you resolved conflicts and staged the files.");
            Bul(c, "git rebase <branch> - replays your commits on top of another branch. History becomes a straight line.");
            Bul(c, "git rebase -i HEAD~3 - interactive rebase of the last three commits: reorder, squash, reword or drop them.");
            Bul(c, "git rebase --continue - continues after you fixed a conflict and staged the file.");
            Bul(c, "git rebase --skip - drops the commit that caused the conflict and continues.");
            Bul(c, "git rebase --abort - cancels the rebase and restores the branch exactly as it was.");
            Bul(c, "git cherry-pick <hash> - copies one commit from anywhere onto the current branch.");
            Bul(c, "git cherry-pick <hash1>..<hash2> - copies a range of commits, oldest first.");
            Bul(c, "git cherry-pick --continue / --abort - the same finish and cancel verbs as merge and rebase.");
            Warn(c, "Do not rebase or cherry-pick commits that other people already pulled. You are creating new copies with new hashes.");

            H2(c, "Conflicts");
            Code(c, "git status\ngit diff\ngit diff --name-only --diff-filter=U\ngit checkout --ours <file>\ngit checkout --theirs <file>\ngit add <file>\ngit restore --staged <file>\ngit merge --abort\ngit rerere");
            Bul(c, "git status - lists conflicted files under Unmerged paths and tells you which operation is paused.");
            Bul(c, "git diff - shows the conflict markers in the working file.");
            Bul(c, "git diff --name-only --diff-filter=U - prints only the conflicted file names. A quick checklist.");
            Bul(c, "git checkout --ours <file> - keeps your side of the file. In a rebase, ours and theirs swap meaning.");
            Bul(c, "git checkout --theirs <file> - keeps the incoming side of the file.");
            Bul(c, "git add <file> - tells Git the conflict is resolved. Then commit, merge --continue, rebase --continue or cherry-pick --continue.");
            Bul(c, "git restore --staged <file> - undoes the resolved marker if you staged the wrong version.");
            Bul(c, "git merge --abort - stops the whole merge and returns to before it started.");
            Bul(c, "git rerere - reuse recorded resolutions: Git remembers how you fixed a conflict and can replay it next time.");

            H2(c, "Remotes: GitHub and other servers");
            Code(c, "git remote -v\ngit remote add origin <url>\ngit remote set-url origin <url>\ngit remote rename <old> <new>\ngit remote remove origin\ngit remote show origin\ngit fetch\ngit fetch --all\ngit fetch --prune\ngit pull\ngit pull --rebase\ngit pull --ff-only\ngit push\ngit push -u origin <branch>\ngit push origin <branch>\ngit push origin --delete <branch>\ngit push --force-with-lease\ngit push --tags\ngit ls-remote");
            Bul(c, "git remote -v - lists the remote names and URLs. origin is the usual name for GitHub.");
            Bul(c, "git remote add origin <url> - connects this repository to a server for the first time.");
            Bul(c, "git remote set-url origin <url> - changes the address, for example after renaming the GitHub repo.");
            Bul(c, "git remote rename <old> <new> - renames a remote. git remote remove origin disconnects it; local history stays.");
            Bul(c, "git remote show origin - detailed information: branches, fetch and push addresses, tracking state.");
            Bul(c, "git fetch - downloads new commits and branches but does not change your files. Safe.");
            Bul(c, "git fetch --all - fetches from every remote. git fetch --prune also removes remote branches that were deleted on the server.");
            Bul(c, "git pull - fetch plus merge into your current branch. The everyday update.");
            Bul(c, "git pull --rebase - fetch, then replay your local commits on top. Keeps history linear and avoids a merge commit.");
            Bul(c, "git pull --ff-only - refuses to create a merge commit. If it fails, you have diverged and must decide manually.");
            Bul(c, "git push - sends your commits to the upstream branch on the server.");
            Bul(c, "git push -u origin <branch> - the first push of a new branch. -u remembers the destination for later pushes.");
            Bul(c, "git push origin <branch> - pushes one branch explicitly, even without an upstream.");
            Bul(c, "git push origin --delete <branch> - deletes a branch on the server. The commits may still be recoverable, but do not rely on it.");
            Bul(c, "git push --force-with-lease - a safer force push: it refuses if someone else pushed in the meantime. Still rewrites history.");
            Bul(c, "git push --tags - sends local tags to the server. Tags are not pushed by a normal push.");
            Bul(c, "git ls-remote - lists branches and tags on the server without downloading anything.");
            Warn(c, "Never use plain --force on a shared branch. Use --force-with-lease and only when you truly must rewrite your own unpublished commits.");

            H2(c, "Tags and releases");
            Code(c, "git tag\ngit tag v1.0\ngit tag -a v1.0 -m \"Release 1.0\"\ngit tag -d v1.0\ngit push origin v1.0\ngit push --tags\ngit fetch --tags\ngit show v1.0");
            Bul(c, "git tag - lists tags in the current repository.");
            Bul(c, "git tag v1.0 - a lightweight tag: just a name pointing at the current commit.");
            Bul(c, "git tag -a v1.0 -m \"Release 1.0\" - an annotated tag with author, date and message. Better for releases.");
            Bul(c, "git tag -d v1.0 - deletes a local tag. It stays on the server until you delete it there too.");
            Bul(c, "git push origin v1.0 - sends one tag. git push --tags sends all of them.");
            Bul(c, "git fetch --tags - downloads tags from the server.");
            Bul(c, "git show v1.0 - shows what the tag points to.");
            Note(c, "A tag is a sticky note on a commit. It does not move when new commits arrive, unlike a branch.");

            c = Ch(list, 17, "Command index A-Z",
                "Every other command, one plain line each.\nUse git help <command> for the full manual.",
                HelpVisualKind.CommandIndex);
            H1(c, "The rest of the toolbox, A to Z");
            P(c, "The chapters above explain the commands you will use most. This page is the index for everything else that ships with Git. Each line is a reminder, not a full lesson. For exact options, run git help <command>.");
            H2(c, "A - B");
            Bul(c, "git add - stage changes for the next commit.");
            Bul(c, "git am - apply patches that arrived by email.");
            Bul(c, "git apply - apply a patch file to the working folder.");
            Bul(c, "git archive - pack a snapshot of the repository into a zip or tar file.");
            Bul(c, "git bisect - binary-search history to find the commit that broke something.");
            Bul(c, "git blame - show who last changed each line of a file.");
            Bul(c, "git branch - list, create, rename or delete branches.");
            Bul(c, "git bugreport - collect system and Git details for a bug report.");
            Bul(c, "git bundle - pack a repository into a single file for offline transfer or backup.");
            H2(c, "C - D");
            Bul(c, "git cat-file - show the type, size or content of a raw Git object.");
            Bul(c, "git check-attr - show which attributes apply to a file.");
            Bul(c, "git check-ignore - explain why a file is ignored.");
            Bul(c, "git check-ref-format - test whether a branch or tag name is valid.");
            Bul(c, "git checkout - the older switch/restore command.");
            Bul(c, "git cherry - list commits on one branch that are not on another.");
            Bul(c, "git cherry-pick - copy a commit onto the current branch.");
            Bul(c, "git clean - delete untracked files and folders.");
            Bul(c, "git clone - copy a repository from a server.");
            Bul(c, "git column - format command output into columns.");
            Bul(c, "git commit - record the staging area as a new commit.");
            Bul(c, "git commit-tree - create a commit object by hand from a tree.");
            Bul(c, "git config - read and write Git settings.");
            Bul(c, "git count-objects - show how much space loose objects take.");
            Bul(c, "git credential - store or erase saved passwords and tokens.");
            Bul(c, "git daemon - serve repositories over a simple read-only protocol.");
            Bul(c, "git describe - name a commit using the nearest tag.");
            Bul(c, "git diff - compare files, the index and commits.");
            Bul(c, "git difftool - open a visual diff tool instead of the console.");
            H2(c, "F - H");
            Bul(c, "git fetch - download commits and branches without changing your files.");
            Bul(c, "git filter-branch - rewrite large parts of history. Old and slow; prefer filter-repo.");
            Bul(c, "git filter-repo - rewrite history and remove big or secret files. External tool.");
            Bul(c, "git for-each-ref - loop over branches, tags and other refs with a format.");
            Bul(c, "git format-patch - turn commits into email patch files.");
            Bul(c, "git fsck - check the repository for broken or missing objects.");
            Bul(c, "git gc - clean up and compress the repository. Runs automatically, but can be forced.");
            Bul(c, "git grep - search tracked files by text or pattern.");
            Bul(c, "git gui - open the built-in graphical interface.");
            Bul(c, "git hash-object - compute the object hash of a file or text.");
            Bul(c, "git help - open the manual for a command or topic.");
            Bul(c, "git hook - run a hook script by name.");
            H2(c, "I - M");
            Bul(c, "git init - create a new repository.");
            Bul(c, "git instaweb - open a temporary web view of the repository.");
            Bul(c, "git log - show commit history.");
            Bul(c, "git lfs - manage large files through Git LFS. External tool.");
            Bul(c, "git ls-files - list tracked files.");
            Bul(c, "git ls-remote - list refs on a remote without fetching.");
            Bul(c, "git ls-tree - list the files inside a tree object or commit.");
            Bul(c, "git maintenance - schedule background repository cleanup.");
            Bul(c, "git merge - combine another branch into the current one.");
            Bul(c, "git merge-base - find the common ancestor of two commits.");
            Bul(c, "git mergetool - open a visual tool to resolve conflicts.");
            Bul(c, "git mktag - create a tag object by hand.");
            Bul(c, "git mktree - create a tree object from a list of files.");
            Bul(c, "git mv - move or rename a file and stage the change.");
            H2(c, "N - R");
            Bul(c, "git name-rev - describe a commit using a branch or tag name.");
            Bul(c, "git notes - attach extra text to a commit without changing it.");
            Bul(c, "git pack-objects - build a compressed pack file. Plumbing.");
            Bul(c, "git pack-refs - compress branch and tag files. Plumbing.");
            Bul(c, "git patch-id - compute a stable id for a patch, useful for duplicate detection.");
            Bul(c, "git prune - delete unreachable objects.");
            Bul(c, "git prune-packed - delete loose objects already stored in packs.");
            Bul(c, "git pull - fetch and integrate the remote branch.");
            Bul(c, "git push - send local commits to a remote.");
            Bul(c, "git range-diff - compare two versions of a patch series.");
            Bul(c, "git rebase - replay commits on a new base.");
            Bul(c, "git reflog - show where branches and HEAD have been.");
            Bul(c, "git remote - manage remote repository addresses.");
            Bul(c, "git repack - pack loose objects into a compressed pack.");
            Bul(c, "git replace - pretend one object is another. For repair and experiments.");
            Bul(c, "git request-pull - produce a summary asking someone to pull your branch.");
            Bul(c, "git rerere - remember and reuse conflict resolutions.");
            Bul(c, "git reset - move the branch pointer and optionally the index and files.");
            Bul(c, "git restore - restore files or unstage changes.");
            Bul(c, "git revert - create a commit that undoes another commit.");
            Bul(c, "git rev-list - list commit hashes, with powerful filters.");
            Bul(c, "git rev-parse - turn names and options into raw hashes and paths.");
            H2(c, "S - T");
            Bul(c, "git send-email - send patch files by email.");
            Bul(c, "git shortlog - summarize commits by author.");
            Bul(c, "git show - display one commit, tag or object.");
            Bul(c, "git show-branch - compare branches in a compact diagram.");
            Bul(c, "git show-ref - list all refs and their hashes.");
            Bul(c, "git sparse-checkout - check out only part of a large repository.");
            Bul(c, "git stash - save uncommitted changes in a drawer.");
            Bul(c, "git status - show the state of the working folder and index.");
            Bul(c, "git stripspace - clean up blank lines and comments in text. Plumbing.");
            Bul(c, "git submodule - keep another repository inside this one.");
            Bul(c, "git switch - move between branches.");
            Bul(c, "git symbolic-ref - read or write the target of HEAD.");
            Bul(c, "git tag - list, create or delete tags.");
            Bul(c, "git update-index - change index entries directly. Plumbing.");
            Bul(c, "git update-ref - change a branch or tag pointer directly. Plumbing.");
            H2(c, "V - Z");
            Bul(c, "git var - print values Git uses, such as the editor or identity.");
            Bul(c, "git verify-commit - check the signature on a commit.");
            Bul(c, "git verify-tag - check the signature on a tag.");
            Bul(c, "git version - print the Git version.");
            Bul(c, "git whatchanged - an old, slow form of git log --raw.");
            Bul(c, "git worktree - check out several branches into separate folders at once.");
            Bul(c, "git write-tree - write the index as a tree object. Plumbing.");
            Note(c, "Plumbing commands are the low-level parts Git itself uses. You rarely need them, but they are real commands and they appear in git help -a.");
            P(c, "Still not sure which command you need? Run git status first, then git help <command>, then read this page again. That order solves most problems.");

            return list;
        }

        public static List<HelpChapter> Russian()
        {
            List<HelpChapter> list = new List<HelpChapter>();
            HelpChapter c;

            c = Ch(list, 0, "Что за чёрт такой Git?",
                "Git — это кнопка «сохраниться» для папки.\nКоммит — фотография папки.\nИстория — фотоальбом.",
                HelpVisualKind.SaveGame);
            H1(c, "Git — это кнопка «сохраниться» для папки.");
            P(c, "Помните, как в игре можно сохраниться перед боссом? Git делает то же самое для папки с файлами.");
            Bul(c, "При сохранении Git запоминает, как выглядел каждый файл. Этот момент называется коммит.");
            Bul(c, "Если что-то сломалось, можно вернуться к старому сохранению.");
            Bul(c, "Если несколько человек работают с одной папкой, Git помогает соединить их изменения. Когда двое изменили одну и ту же строку, Git останавливается и спрашивает, что оставить.");
            Bul(c, "Git — не GitHub. Git работает на вашем компьютере. GitHub — сайт, на котором лежит копия.");
            Bul(c, "Папка, за которой следит Git, называется репозиторий (репо).");
            Think(c, "Коммит — это фотография папки. История — фотоальбом. Индекс — стол, на который вы раскладываете вещи перед фотографией.");
            P(c, "Понимать всё сразу не нужно. Слева есть список глав. В главе 1 объясняются четыре места, из которых состоит весь Git.");

            c = Ch(list, 1, "Четыре места",
                "Рабочая папка -> Индекс -> История -> GitHub.\nПоймите эти четыре прямоугольника, и Git перестанет пугать.",
                HelpVisualKind.FourPlaces);
            H1(c, "У Git есть четыре места. В этом весь фокус.");
            Bul(c, "1. Рабочая папка — файлы, которые вы видите и редактируете. Это ваш стол.");
            Bul(c, "2. Индекс (staging area) — комната ожидания. Сюда вы кладёте файлы для следующего коммита.");
            Bul(c, "3. Локальная история — фотоальбом в скрытой папке .git на вашем компьютере.");
            Bul(c, "4. Удалённый репозиторий — копия на GitHub или другом сервере. Безопасная копия в облаке.");
            P(c, "EchoGit2 показывает это так: Changes — рабочая папка против комнаты ожидания. Staged — комната ожидания против последней фотографии (HEAD).");
            Note(c, "Один и тот же файл может быть в обоих списках. Это нормально: в комнате ожидания одна версия, а в рабочей папке уже более новая.");
            Think(c, "Stage — положить файл в комнату ожидания. Commit — сфотографировать комнату ожидания. Push — отправить фотоальбом на GitHub.");

            c = Ch(list, 2, "Ежедневный цикл",
                "Pull -> изменить -> посмотреть -> Stage -> Commit -> Push.\nЭто вся обычная работа.",
                HelpVisualKind.Loop);
            H1(c, "Ежедневный цикл");
            P(c, "Делайте это каждый день. Остальное можно игнорировать, пока оно не понадобится.");
            Bul(c, "1. Pull — получить свежую копию с сервера перед началом работы.");
            Bul(c, "2. Изменить файлы.");
            Bul(c, "3. Посмотреть diff — цветные строки показывают, что именно изменилось.");
            Bul(c, "4. Stage all — положить изменения в комнату ожидания.");
            Bul(c, "5. Написать короткое сообщение и нажать Commit — сделать фотографию.");
            Bul(c, "6. Push — отправить новые фотографии на GitHub.");
            Code(c, "git pull\ngit add -A\ngit commit -m \"Короткая заметка\"\ngit push");
            Think(c, "Если запомнить только одну строку: Pull, изменить, Stage all, Commit, Push.");

            c = Ch(list, 3, "Буквы M, A, D",
                "M — изменён, A — добавлен, D — удалён,\nR — переименован, U — конфликт, ? — Git не знает файл.",
                HelpVisualKind.Badges);
            H1(c, "Маленькие цветные буквы");
            Bul(c, "M = modified. Файл уже был в Git, но его содержимое изменилось.");
            Bul(c, "A = added. Новый файл положен в комнату ожидания.");
            Bul(c, "D = deleted. Файл удалён.");
            Bul(c, "R = renamed. Git заметил, что у файла новое имя.");
            Bul(c, "U = unmerged. Есть конфликт. Перейдите в главу 7.");
            Bul(c, "? = untracked. Новый файл, который Git пока не знает. Его нужно проиндексировать.");
            P(c, "Строки в Staged уже лежат в комнате ожидания. Строки в Changes пока только на вашем столе.");
            Think(c, "Буква — это не ошибка. Это ярлык, который говорит, что случилось с файлом.");

            c = Ch(list, 4, "Индекс: ожидание",
                "Stage кладёт файлы в комнату ожидания.\nCommit фотографирует. Unstage просто вынимает файл обратно.",
                HelpVisualKind.Staging);
            H1(c, "Индексация — это комната ожидания, а не сохранение");
            P(c, "Stage ничего не сохраняет навсегда. Он только выбирает, что попадёт в следующий коммит.");
            Bul(c, "Stage — положить этот файл в комнату ожидания.");
            Bul(c, "Stage all — положить туда все изменения (git add -A).");
            Bul(c, "Unstage — вынуть файл из комнаты ожидания. Сам файл остаётся на диске.");
            Bul(c, "Discard — выбросить изменения файла в мусор и вернуть старую версию. Это нельзя отменить.");
            Note(c, "Почему файл исчез после Stage all? Если комната ожидания точно совпадает с последней фотографией (HEAD), Git нечего сохранять и прячет файл. Это нормально, особенно после разрешения конфликта кнопкой Accept current. Смотрите главу 7 и вопрос 1 в главе 12.");
            Think(c, "Stage не делает фотографию. Он только раскладывает вещи на столе перед фотографией.");

            c = Ch(list, 5, "Коммиты: сохранения",
                "Коммит — сохранение с запиской.\nИстория — линия таких сохранений.",
                HelpVisualKind.Timeline);
            H1(c, "Коммит — это сохранение с запиской");
            P(c, "Коммит берёт всё из комнаты ожидания и записывает как один сохранённый момент в истории. В него попадают только проиндексированные файлы.");
            Bul(c, "Пишите коротко: «Исправить вход в систему», а не «всякое».");
            Bul(c, "Подробности можно добавить со второй строки после пустой строки.");
            Bul(c, "Amend last commit заменяет последнее сохранение. Используйте только до отправки.");
            Bul(c, "Ctrl+Enter — быстрый способ сделать коммит.");
            Warn(c, "Не делайте amend для коммита, который другие люди уже получили. Вы перепишете общую историю.");
            Think(c, "Коммит — это фотография. Сообщение — подпись на обратной стороне фотографии.");

            c = Ch(list, 6, "Ветки",
                "Ветка — параллельная линия сохранений.\nmain — обычно обычная линия.",
                HelpVisualKind.Branches);
            H1(c, "Ветки — это параллельные линии истории");
            P(c, "Ветка позволяет попробовать что-то, не ломая обычную линию. Обычная линия обычно называется main или master.");
            Bul(c, "Переключить ветку — перейти на другую линию.");
            Bul(c, "Новая ветка — начать новую линию от текущего сохранения.");
            Bul(c, "Merge — соединить другую линию с вашей.");
            Bul(c, "Если линии меняли разные файлы, Git соединит их без вопросов.");
            Bul(c, "Если обе линии меняли одну строку, будет конфликт. Это глава 7.");
            Think(c, "Ветка — это копия фотоальбома, в которой можно рисовать, не трогая оригинал.");

            c = Ch(list, 7, "Конфликты",
                "Две стрелки попали в одну строку.\nGit останавливается и спрашивает, что оставить.",
                HelpVisualKind.Conflict);
            H1(c, "Конфликт означает, что Git нужен человек");
            P(c, "Две ветки изменили одну и ту же строку, или одна сторона удалила файл, который другая изменила. Git не угадывает. Он пишет маркеры и останавливается.");
            Code(c, "<<<<<<< HEAD\nваша строка\n=======\nих строка\n>>>>>>> feature");
            Bul(c, "Accept current оставляет вашу строку (синюю).");
            Bul(c, "Accept incoming оставляет их строку (красную).");
            Bul(c, "Keep both записывает обе строки одну за другой.");
            Bul(c, "Или отредактируйте текст сами и удалите все строки маркеров.");
            Bul(c, "Нажмите Ctrl+S. Файл сохранится и попадёт в комнату ожидания.");
            Bul(c, "Когда все конфликты разрешены, сделайте коммит слияния.");
            Bul(c, "Прервать всё: git merge --abort, git rebase --abort или git cherry-pick --abort.");
            Note(c, "ОЧЕНЬ ВАЖНО: если выбрать Accept current и результат совпадёт с HEAD, файл исчезнет из обоих списков. Он не потерян. Git нечего сохранять. Слияние ещё не закончено. Сделайте коммит, чтобы завершить его. git status напишет: All conflicts fixed but you are still merging.");
            Think(c, "Конфликт — это не поломка. Это Git говорит: я не могу выбрать за вас.");

            c = Ch(list, 8, "GitHub и удалённая копия",
                "На компьютере и на GitHub лежат копии.\nFetch проверяет, Pull забирает, Push отправляет.",
                HelpVisualKind.Remote);
            H1(c, "GitHub — это копия в облаке");
            P(c, "Git на вашем компьютере и GitHub в интернете — две копии одного альбома. Они не обновляются сами по себе.");
            Bul(c, "Fetch — проверить, есть ли на GitHub новые фотографии. Ваши файлы не меняются.");
            Bul(c, "Pull — забрать новые фотографии в свой альбом.");
            Bul(c, "Push — отправить свои новые фотографии на GitHub.");
            Bul(c, "Ahead и behind показывают, сколько коммитов не хватает каждой стороне.");
            Bul(c, "Если push отклонён, сначала сделайте pull, разрешите конфликты, затем снова push.");
            Bul(c, "Первый push задаёт upstream, и следующие push уже знают, куда отправлять.");
            Warn(c, "Не делайте force push в общую ветку. Это может стереть работу других людей.");
            Think(c, "Fetch — заглянуть в почтовый ящик. Pull — достать письма. Push — отправить свои письма.");

            c = Ch(list, 9, "Отмена",
                "Unstage = вынуть из коробки. Discard = уничтожить.\nRevert = безопасная отмена. Reflog = спасение.",
                HelpVisualKind.Rewind);
            H1(c, "Кнопки отмены: от безопасных до опасных");
            Bul(c, "Unstage — вынуть из комнаты ожидания. Файл остаётся на диске.");
            Bul(c, "Discard — вернуть старую версию и потерять изменения. Отменить нельзя.");
            Bul(c, "git revert <hash> — безопасная отмена коммита, который уже отправлен. Создаёт новый коммит.");
            Bul(c, "git reset --soft HEAD~1 — отменить последний коммит, но оставить изменения в комнате ожидания.");
            Bul(c, "git reset --hard — выбросить коммит и все изменения. Огнемёт. Осторожно.");
            Bul(c, "git reflog — показывает, где вы были. Может спасти потерянный коммит.");
            Bul(c, "git stash — убрать временные изменения в ящик; git stash pop вернёт их.");
            Warn(c, "Discard, reset --hard и clean -fd удаляют работу, которая не была закоммичена. Git не сможет её вернуть.");
            Think(c, "Reflog — это камера наблюдения. Она помнит последние сохранения, даже если ветка исчезла.");

            c = Ch(list, 10, "Консоль",
                "Консоль — это настоящая командная строка.\nЕё можно игнорировать и пользоваться только кнопками.",
                HelpVisualKind.Console);
            H1(c, "Консоль не обязательна");
            P(c, "Вкладка Console — это настоящая командная строка в папке репозитория. Её можно игнорировать и пользоваться только кнопками. Если вы скопировали команду из интернета, вставьте её туда.");
            Code(c, "git status\ngit log --oneline --graph --all\ngit diff\ngit add -p\ngit stash\ngit reflog");
            Bul(c, "Enter выполняет команду или отправляет ввод выполняющейся команде.");
            Bul(c, "Ctrl+C или Stop отменяет выполняющуюся команду.");
            Bul(c, "Up и Down вызывают старые команды.");
            Bul(c, "Список Changes обновляется, когда команда заканчивается.");
            Warn(c, "Прочитайте команду перед нажатием Enter. Команды с reset --hard, clean или force могут удалить работу.");

            c = Ch(list, 11, "Горячие клавиши",
                "F1, Ctrl+Enter, F5, Ctrl+O.\nЭтих четырёх хватает почти всегда.",
                HelpVisualKind.Keys);
            H1(c, "Клавиши, которые стоит запомнить");
            Bul(c, "Ctrl+O — открыть репозиторий.");
            Bul(c, "F1 — открыть эту справку.");
            Bul(c, "F5 — обновить всё.");
            Bul(c, "Ctrl+Enter — сделать коммит.");
            Bul(c, "Ctrl+1 / Ctrl+2 / Ctrl+3 — вкладки Diff / History / Console.");
            Bul(c, "Ctrl+L — перейти к вводу консоли.");
            Bul(c, "Esc — закрыть окно.");
            P(c, "Этого достаточно. Остальное можно не запоминать.");

            c = Ch(list, 12, "Проблемы и ответы",
                "Если что-то выглядит странно, прочитайте ответ,\nпрежде чем нажимать страшную кнопку.",
                HelpVisualKind.Question);
            H1(c, "Проблемы и простые ответы");
            H2(c, "Я разрешил конфликт, и файл исчез. Где он?");
            P(c, "Если вы нажали Accept current, результат совпал с тем, что уже было в HEAD. Git нечего сохранять, поэтому он прячет файл. Слияние ещё не закончено. Сделайте один коммит, чтобы завершить слияние. Это нормальное поведение Git, файл не потерян.");
            H2(c, "Git пишет «Nothing to commit»");
            P(c, "В комнате ожидания ничего нет, или она совпадает с последней фотографией. Проверьте группу Staged и выполните git diff --cached.");
            H2(c, "Push отклонён");
            P(c, "На GitHub есть коммиты, которых нет у вас. Сначала сделайте pull (обычно лучше git pull --rebase), исправьте конфликты, затем push.");
            H2(c, "Я попал в detached HEAD");
            P(c, "Вы стоите на старой фотографии, а не на ветке. Сразу создайте ветку: git switch -c my-work.");
            H2(c, "Я закрыл окно, и изменения пропали");
            P(c, "Изменения, которые не были закоммичены или спрятаны в stash, не попадают в Git. Проверьте рабочую папку и Корзину. Поэтому коммитить нужно часто.");
            H2(c, "Появились предупреждения про LF и CRLF");
            P(c, "Windows и Linux по-разному обозначают конец строки. На Windows часто используют git config --global core.autocrlf true. Если в diff нет реальных изменений, предупреждение можно игнорировать.");

            c = Ch(list, 13, "Правила безопасности",
                "Коммитьте часто. Делайте pull перед push.\nНикогда не делайте force push в общую ветку.",
                HelpVisualKind.Shield);
            H1(c, "Правила безопасности для людей");
            Bul(c, "Маленькие коммиты легко понять и легко отменить.");
            Bul(c, "Делайте pull перед push.");
            Bul(c, "Не делайте force push в общую ветку.");
            Bul(c, "Читайте команды, в которых есть reset --hard, clean, force или rm.");
            Bul(c, "Перед переключением ветки сделайте коммит или stash.");
            Bul(c, "Если что-то выглядит страшно, остановитесь и прочитайте эту справку.");
            Bul(c, "Резервная копия важных файлов никогда не помешает. Git — не волшебство.");

            c = Ch(list, 14, "Команды: старт и обзор",
                "Зелёный блок — что вводить в консоли.\nПункт — что делает каждая строка.",
                HelpVisualKind.Command);
            H1(c, "Справочник команд: настройка и осмотр");
            P(c, "Это словарная часть справки. Откройте вкладку Console: вставьте команду, прочитайте её и нажмите Enter. Текст в <угловых скобках> — заглушка: замените его на своё имя файла, ветки, имя или хеш.");
            Note(c, "Запоминать ничего не нужно. Найдите задачу, скопируйте команду, сначала прочитайте объяснение. Если сомневаетесь, начните с git status.");
            H2(c, "Первая настройка");
            Code(c, "git --version\ngit config --global user.name \"Ваше Имя\"\ngit config --global user.email \"you@example.com\"\ngit config --global core.autocrlf true\ngit config --global init.defaultBranch main\ngit config --global core.editor \"notepad\"\ngit config --global alias.st status\ngit config --list");
            Bul(c, "git --version — показывает установленную версию Git.");
            Bul(c, "git config --global user.name ... — имя, которое записывается в каждый ваш коммит.");
            Bul(c, "git config --global user.email ... — почта в каждом коммите. Используйте ту же, что на GitHub.");
            Bul(c, "git config --global core.autocrlf true — разумная настройка концов строк в Windows. Убирает большую часть шума LF/CRLF.");
            Bul(c, "git config --global init.defaultBranch main — новые репозитории начинаются с ветки main.");
            Bul(c, "git config --global core.editor \"notepad\" — редактор, который Git открывает для длинных сообщений.");
            Bul(c, "git config --global alias.st status — создаёт сокращение: git st теперь значит git status.");
            Bul(c, "git config --list — печатает все настройки. Добавьте --global для своих настроек, --local внутри репозитория — только для него.");
            Bul(c, "git config --global --unset <ключ> — удаляет одну настройку. git config --global --edit открывает их в редакторе.");

            H2(c, "Создать или скопировать репозиторий");
            Code(c, "git init\ngit init my-project\ngit clone <url>\ngit clone <url> my-folder\ngit clone --depth 1 <url>\ngit clone --branch <name> <url>\ngit help <command>\ngit help -a\ngit help -g");
            Bul(c, "git init — превращает текущую папку в репозиторий. Создаёт скрытую папку .git.");
            Bul(c, "git init my-project — создаёт новую папку и делает её репозиторием.");
            Bul(c, "git clone <url> — скачивает полную копию репозитория вместе с историей в новую папку.");
            Bul(c, "git clone <url> my-folder — то же, но папка получает выбранное вами имя.");
            Bul(c, "git clone --depth 1 <url> — поверхностная копия: только последний коммит. Быстрее, но без старой истории.");
            Bul(c, "git clone --branch <name> <url> — клонирует и сразу переключает на указанную ветку.");
            Bul(c, "git help <command> — открывает полное руководство по одной команде.");
            Bul(c, "git help -a — перечисляет все команды, которые знает Git.");
            Bul(c, "git help -g — перечисляет темы справки, например про ревизии или глоссарий.");

            H2(c, "Статус, журнал и показ коммитов");
            Code(c, "git status\ngit status -s\ngit status -sb\ngit log\ngit log --oneline\ngit log --oneline --graph --all --decorate\ngit log -5\ngit log --stat\ngit log -p\ngit log --follow <file>\ngit log --author=\"Имя\"\ngit log --since=\"2026-01-01\"\ngit show <hash>\ngit show <hash>:<file>");
            Bul(c, "git status — что изменено, что в индексе, на какой вы ветке и не идёт ли слияние.");
            Bul(c, "git status -s — короткая форма: две буквы на файл. Первая буква — сторона индекса, вторая — рабочая сторона.");
            Bul(c, "git status -sb — короткая форма плюс имя ветки и отставание/опережение.");
            Bul(c, "git log — история коммитов, новые сверху, с хешем, автором, датой и сообщением.");
            Bul(c, "git log --oneline — одна короткая строка на коммит.");
            Bul(c, "git log --oneline --graph --all --decorate — картинка: ветки, слияния и теги. Лучшая команда истории.");
            Bul(c, "git log -5 — только последние пять коммитов. Число можно менять.");
            Bul(c, "git log --stat — какие файлы затронул каждый коммит и сколько строк изменилось.");
            Bul(c, "git log -p — полный патч (diff) каждого коммита. Долго, но подробно.");
            Bul(c, "git log --follow <file> — история одного файла, даже если его переименовали.");
            Bul(c, "git log --author=\"Имя\" — только коммиты этого автора. --since и --until фильтруют по дате.");
            Bul(c, "git show <hash> — всё про один коммит: сообщение, автор, diff.");
            Bul(c, "git show <hash>:<file> — содержимое файла в том коммите, без изменения ваших файлов.");
            Bul(c, "git show --stat <hash> — краткая сводка одного коммита вместо полного diff.");

            H2(c, "Сравнение через diff");
            Code(c, "git diff\ngit diff --staged\ngit diff --cached\ngit diff HEAD\ngit diff <branch1>..<branch2>\ngit diff --stat\ngit diff --name-only\ngit diff --word-diff\ngit diff -- <file>");
            Bul(c, "git diff — рабочая папка против индекса: что ещё не проиндексировано.");
            Bul(c, "git diff --staged (или --cached) — индекс против последнего коммита: что войдёт в следующий коммит.");
            Bul(c, "git diff HEAD — рабочая папка и индекс вместе против последнего коммита: все незакоммиченные изменения.");
            Bul(c, "git diff <branch1>..<branch2> — разница между двумя ветками. Добавьте --stat для сводки.");
            Bul(c, "git diff --stat — только имена файлов и число строк, без цветных строк.");
            Bul(c, "git diff --name-only — только имена изменённых файлов. Удобно для скриптов.");
            Bul(c, "git diff --word-diff — подсвечивает изменённые слова, а не целые строки.");
            Bul(c, "git diff -- <file> — ограничивает diff одним файлом или папкой.");

            H2(c, "Поиск");
            Code(c, "git blame <file>\ngit blame -L 10,30 <file>\ngit grep -n \"text\"\ngit grep --cached \"text\"\ngit log -S \"text\"\ngit log -G \"regex\"\ngit shortlog -sn\ngit describe --tags\ngit rev-parse HEAD\ngit rev-parse --abbrev-ref HEAD\ngit ls-files\ngit check-ignore -v <file>");
            Bul(c, "git blame <file> — показывает, какой коммит и автор последним менял каждую строку.");
            Bul(c, "git blame -L 10,30 <file> — то же, но только строки с 10 по 30.");
            Bul(c, "git grep -n \"text\" — ищет в отслеживаемых файлах и печатает номера строк.");
            Bul(c, "git grep --cached \"text\" — ищет в индексе, а не в рабочей папке.");
            Bul(c, "git log -S \"text\" — находит коммиты, которые добавили или удалили этот текст.");
            Bul(c, "git log -G \"regex\" — находит коммиты, чей diff совпадает с регулярным выражением.");
            Bul(c, "git shortlog -sn — число коммитов по авторам, больше всех сверху.");
            Bul(c, "git describe --tags — ближайший тег плюс число коммитов после него. Удобное имя версии.");
            Bul(c, "git rev-parse HEAD — полный хеш текущего коммита.");
            Bul(c, "git rev-parse --abbrev-ref HEAD — имя текущей ветки.");
            Bul(c, "git ls-files — все файлы, которые отслеживает Git.");
            Bul(c, "git check-ignore -v <file> — объясняет, какое правило .gitignore игнорирует файл.");

            c = Ch(list, 15, "Команды: файлы и отмена",
                "Add, restore, commit, revert, reset, stash.\nКоманды, которые меняют файлы и историю.",
                HelpVisualKind.Command);
            H1(c, "Справочник команд: файлы, коммиты и отмена");
            P(c, "Это команды за кнопками Stage, Commit, Discard и Undo. Читайте предупреждения: некоторые из них действительно выбрасывают работу.");
            H2(c, "Индекс, отмена индекса, сброс файла");
            Code(c, "git add <file>\ngit add .\ngit add -A\ngit add -u\ngit add -p\ngit add -N <file>\ngit restore --staged <file>\ngit reset HEAD <file>\ngit restore <file>\ngit checkout -- <file>\ngit restore --source=<hash> <file>\ngit rm <file>\ngit rm --cached <file>\ngit mv <old> <new>");
            Bul(c, "git add <file> — кладёт текущее содержимое файла в индекс (комнату ожидания).");
            Bul(c, "git add . — индексирует новые и изменённые файлы в текущей папке, но не удаления выше неё.");
            Bul(c, "git add -A — индексирует всё: новые, изменённые и удалённые файлы. Обычный Stage all.");
            Bul(c, "git add -u — индексирует только изменения уже известных файлов: изменённые и удалённые, без новых.");
            Bul(c, "git add -p — спрашивает по кусочкам, что индексировать. Медленнее, но коммиты чище.");
            Bul(c, "git add -N <file> — записывает, что новый файл существует, но пока не индексирует содержимое.");
            Bul(c, "git restore --staged <file> — вынимает файл из комнаты ожидания. Сам файл не трогается. Это Unstage.");
            Bul(c, "git reset HEAD <file> — старый способ отменить индексацию. Результат тот же, но в новом Git используйте restore.");
            Bul(c, "git restore <file> — выбрасывает неиндексированные изменения и возвращает последнюю версию из коммита. Это Discard. Отменить нельзя.");
            Bul(c, "git checkout -- <file> — старое написание Discard.");
            Bul(c, "git restore --source=<hash> <file> — возвращает один файл из старого коммита, не двигая ветку.");
            Bul(c, "git rm <file> — удаляет файл с диска и индексирует удаление.");
            Bul(c, "git rm --cached <file> — перестаёт отслеживать файл, но оставляет его на диске. Полезно, если файл закоммитили по ошибке.");
            Bul(c, "git mv <old> <new> — переименовывает или перемещает файл и индексирует переименование.");

            H2(c, "Коммит");
            Code(c, "git commit -m \"message\"\ngit commit\ngit commit -am \"message\"\ngit commit --amend\ngit commit --amend --no-edit\ngit commit --allow-empty -m \"message\"\ngit commit --fixup <hash>\ngit commit -v");
            Bul(c, "git commit -m \"message\" — делает фотографию индекса с сообщением в одну строку.");
            Bul(c, "git commit — то же, но открывает редактор для длинного сообщения. Первая строка — заголовок, потом пустая строка, потом подробности.");
            Bul(c, "git commit -am \"message\" — индексирует изменения отслеживаемых файлов и коммитит одним шагом. Новые файлы не попадут.");
            Bul(c, "git commit --amend — заменяет последний коммит новым. Чтобы исправить сообщение или добавить забытый файл.");
            Bul(c, "git commit --amend --no-edit — заменяет коммит, но оставляет старое сообщение. Удобно после добавления забытого файла.");
            Bul(c, "git commit --allow-empty -m \"message\" — коммит без изменений. Редко, но бывает нужно как метка.");
            Bul(c, "git commit --fixup <hash> — помечает коммит как исправление старого, для интерактивного rebase.");
            Bul(c, "git commit -v — показывает diff в редакторе, пока вы пишете сообщение. Помогает описать изменения.");
            Warn(c, "Делайте amend только для коммита, который ещё не отправлен. Amend общей истории заставит всех остальных чинить свои копии.");

            H2(c, "Отмена и спасение");
            Code(c, "git revert <hash>\ngit revert --no-commit <hash>\ngit revert --abort\ngit reset --soft HEAD~1\ngit reset HEAD~1\ngit reset --hard HEAD~1\ngit reflog\ngit reset --hard <hash>\ngit clean -n\ngit clean -fd\ngit clean -fdx\ngit stash\ngit stash push -m \"note\"\ngit stash list\ngit stash pop\ngit stash apply\ngit stash drop\ngit stash clear\ngit stash branch <name>");
            Bul(c, "git revert <hash> — создаёт новый коммит, который отменяет старый. Безопасная отмена уже отправленного коммита.");
            Bul(c, "git revert --no-commit <hash> — готовит отмену, но даёт вам отредактировать и закоммитить её самому. Несколько отмен можно собрать в один коммит.");
            Bul(c, "git revert --abort — отменяет revert, который упёрся в конфликт.");
            Bul(c, "git reset --soft HEAD~1 — убирает последний коммит, но оставляет все его изменения в индексе. Удобно переделать коммит.");
            Bul(c, "git reset HEAD~1 — убирает последний коммит и снимает изменения с индекса, но оставляет файлы. Обычный mixed reset.");
            Bul(c, "git reset --hard HEAD~1 — убирает коммит и удаляет его изменения. Опасно: незакоммиченная работа на пути теряется.");
            Bul(c, "git reflog — камера наблюдения: все места, где был HEAD, включая коммиты, на которые не указывает ни одна ветка.");
            Bul(c, "git reset --hard <hash> — прыжок назад к тому сохранению. Хеш из reflog спасает потерянный коммит.");
            Bul(c, "git clean -n — показывает, какие неотслеживаемые файлы и папки удалит clean. Всегда запускайте сначала.");
            Bul(c, "git clean -fd — удаляет неотслеживаемые файлы и папки. Они никогда не были в Git, и Git их не вернёт.");
            Bul(c, "git clean -fdx — то же плюс игнорируемые файлы, например результаты сборки. Ещё разрушительнее.");
            Bul(c, "git stash — убирает незакоммиченные изменения в ящик и оставляет чистую рабочую папку.");
            Bul(c, "git stash push -m \"note\" — то же, но с подписью, чтобы различать сохранения.");
            Bul(c, "git stash list — показывает ящик: все сохранения с номерами.");
            Bul(c, "git stash pop — достаёт последнее сохранение и убирает его из ящика.");
            Bul(c, "git stash apply — достаёт сохранение, но оставляет копию в ящике. По имени: git stash apply stash@{2}.");
            Bul(c, "git stash drop — удаляет одно сохранение из ящика. git stash clear удаляет все.");
            Bul(c, "git stash branch <name> — создаёт ветку от места сохранения и применяет stash там. Помогает, когда pop даёт конфликт.");
            Warn(c, "Discard, reset --hard и clean удаляют работу, которая не была закоммичена. Проверьте трижды. Git не вернёт то, чего никогда не видел.");

            c = Ch(list, 16, "Команды: ветки и сервер",
                "Branch, switch, merge, rebase, fetch, pull, push.\nКоманды, которые двигают работу между людьми.",
                HelpVisualKind.Command);
            H1(c, "Справочник команд: ветки, слияния и серверы");
            P(c, "Эти команды решают, на какой линии истории вы стоите и как копии ходят между вашим компьютером и GitHub.");
            H2(c, "Ветки");
            Code(c, "git branch\ngit branch -a\ngit branch -vv\ngit branch <name>\ngit branch <name> <start>\ngit branch -d <name>\ngit branch -D <name>\ngit branch -m <new>\ngit branch -m <old> <new>\ngit switch <name>\ngit switch -c <name>\ngit switch -C <name>\ngit switch -\ngit checkout <name>\ngit checkout -b <name>");
            Bul(c, "git branch — список локальных веток. Текущая отмечена звёздочкой.");
            Bul(c, "git branch -a — локальные и удалённые ветки.");
            Bul(c, "git branch -vv — ветки с их upstream и последним коммитом. Видно, кто отстал или ушёл вперёд.");
            Bul(c, "git branch <name> — создаёт ветку на текущем коммите, но не переключается на неё.");
            Bul(c, "git branch <name> <start> — создаёт ветку на другом коммите или ветке.");
            Bul(c, "git branch -d <name> — удаляет уже слитую ветку. Git откажется, если потеряются коммиты.");
            Bul(c, "git branch -D <name> — удаляет ветку силой, даже с неслитыми коммитами. Проверьте дважды.");
            Bul(c, "git branch -m <new> — переименовывает текущую ветку. git branch -m <old> <new> — другую.");
            Bul(c, "git switch <name> — переходит на существующую ветку. Современная команда.");
            Bul(c, "git switch -c <name> — создаёт ветку и сразу переходит на неё.");
            Bul(c, "git switch -C <name> — создаёт или сбрасывает существующую ветку на текущий коммит. Силовая.");
            Bul(c, "git switch - — возвращает на предыдущую ветку. Очень удобно.");
            Bul(c, "git checkout <name> — старый способ переключения веток. Работает везде.");
            Bul(c, "git checkout -b <name> — старый способ создать и переключиться.");

            H2(c, "Слияние, rebase, cherry-pick");
            Code(c, "git merge <branch>\ngit merge --no-ff <branch>\ngit merge --squash <branch>\ngit merge --abort\ngit merge --continue\ngit rebase <branch>\ngit rebase -i HEAD~3\ngit rebase --continue\ngit rebase --skip\ngit rebase --abort\ngit cherry-pick <hash>\ngit cherry-pick <hash1>..<hash2>\ngit cherry-pick --continue\ngit cherry-pick --abort");
            Bul(c, "git merge <branch> — вливает другую ветку в текущую. Если одну строку меняли с обеих сторон, будет конфликт.");
            Bul(c, "git merge --no-ff <branch> — всегда создаёт коммит слияния, даже если можно было просто перемотать. Форма ветки остаётся видна.");
            Bul(c, "git merge --squash <branch> — кладёт изменения другой ветки в индекс одним набором, без коммита слияния.");
            Bul(c, "git merge --abort — отменяет слияние и всё возвращает. Если конфликты слишком запутаны.");
            Bul(c, "git merge --continue — завершает слияние после разрешения конфликтов и индексации файлов.");
            Bul(c, "git rebase <branch> — проигрывает ваши коммиты поверх другой ветки. История становится прямой.");
            Bul(c, "git rebase -i HEAD~3 — интерактивный rebase последних трёх коммитов: переставить, склеить, переписать или выбросить.");
            Bul(c, "git rebase --continue — продолжает после исправления конфликта и индексации файла.");
            Bul(c, "git rebase --skip — выбрасывает коммит, вызвавший конфликт, и продолжает.");
            Bul(c, "git rebase --abort — отменяет rebase и возвращает ветку точно как было.");
            Bul(c, "git cherry-pick <hash> — копирует один коммит откуда угодно в текущую ветку.");
            Bul(c, "git cherry-pick <hash1>..<hash2> — копирует диапазон коммитов, от старых к новым.");
            Bul(c, "git cherry-pick --continue / --abort — те же команды завершения и отмены, что у merge и rebase.");
            Warn(c, "Не делайте rebase или cherry-pick коммитов, которые другие уже забрали. Вы создаёте новые копии с новыми хешами.");

            H2(c, "Конфликты");
            Code(c, "git status\ngit diff\ngit diff --name-only --diff-filter=U\ngit checkout --ours <file>\ngit checkout --theirs <file>\ngit add <file>\ngit restore --staged <file>\ngit merge --abort\ngit rerere");
            Bul(c, "git status — показывает конфликтные файлы в разделе Unmerged paths и какая операция приостановлена.");
            Bul(c, "git diff — показывает маркеры конфликта в рабочем файле.");
            Bul(c, "git diff --name-only --diff-filter=U — печатает только имена конфликтных файлов. Быстрый список.");
            Bul(c, "git checkout --ours <file> — оставляет вашу сторону файла. Во время rebase ours и theirs меняются местами.");
            Bul(c, "git checkout --theirs <file> — оставляет входящую сторону файла.");
            Bul(c, "git add <file> — говорит Git, что конфликт разрешён. Затем commit, merge --continue, rebase --continue или cherry-pick --continue.");
            Bul(c, "git restore --staged <file> — убирает отметку разрешения, если вы проиндексировали не ту версию.");
            Bul(c, "git merge --abort — останавливает всё слияние и возвращает состояние до него.");
            Bul(c, "git rerere — повторно использует записанные разрешения: Git запоминает, как вы исправили конфликт, и может повторить это в следующий раз.");

            H2(c, "Удалённые репозитории: GitHub и другие серверы");
            Code(c, "git remote -v\ngit remote add origin <url>\ngit remote set-url origin <url>\ngit remote rename <old> <new>\ngit remote remove origin\ngit remote show origin\ngit fetch\ngit fetch --all\ngit fetch --prune\ngit pull\ngit pull --rebase\ngit pull --ff-only\ngit push\ngit push -u origin <branch>\ngit push origin <branch>\ngit push origin --delete <branch>\ngit push --force-with-lease\ngit push --tags\ngit ls-remote");
            Bul(c, "git remote -v — список имён и адресов удалённых репозиториев. origin — обычное имя для GitHub.");
            Bul(c, "git remote add origin <url> — впервые подключает репозиторий к серверу.");
            Bul(c, "git remote set-url origin <url> — меняет адрес, например после переименования репозитория на GitHub.");
            Bul(c, "git remote rename <old> <new> — переименовывает remote. git remote remove origin отключает его; локальная история остаётся.");
            Bul(c, "git remote show origin — подробности: ветки, адреса получения и отправки, состояние отслеживания.");
            Bul(c, "git fetch — скачивает новые коммиты и ветки, но не меняет ваши файлы. Безопасно.");
            Bul(c, "git fetch --all — скачивает со всех remote. git fetch --prune ещё и убирает ветки, удалённые на сервере.");
            Bul(c, "git pull — fetch плюс слияние в текущую ветку. Обычное обновление.");
            Bul(c, "git pull --rebase — fetch, затем проигрывает ваши локальные коммиты сверху. История остаётся прямой, без коммита слияния.");
            Bul(c, "git pull --ff-only — отказывается создавать коммит слияния. Если не получается, ветки разошлись, решайте вручную.");
            Bul(c, "git push — отправляет ваши коммиты в upstream-ветку на сервере.");
            Bul(c, "git push -u origin <branch> — первый push новой ветки. -u запоминает адрес для следующих push.");
            Bul(c, "git push origin <branch> — отправляет одну ветку явно, даже без upstream.");
            Bul(c, "git push origin --delete <branch> — удаляет ветку на сервере. Коммиты, возможно, ещё восстановимы, но не полагайтесь на это.");
            Bul(c, "git push --force-with-lease — более безопасный force push: откажется, если кто-то успел отправить свои изменения. Всё равно переписывает историю.");
            Bul(c, "git push --tags — отправляет локальные теги на сервер. Обычный push теги не отправляет.");
            Bul(c, "git ls-remote — список веток и тегов на сервере без скачивания.");
            Warn(c, "Никогда не используйте простой --force в общей ветке. Только --force-with-lease и только для своих ещё не опубликованных коммитов.");

            H2(c, "Теги и релизы");
            Code(c, "git tag\ngit tag v1.0\ngit tag -a v1.0 -m \"Release 1.0\"\ngit tag -d v1.0\ngit push origin v1.0\ngit push --tags\ngit fetch --tags\ngit show v1.0");
            Bul(c, "git tag — список тегов в текущем репозитории.");
            Bul(c, "git tag v1.0 — лёгкий тег: просто имя, указывающее на текущий коммит.");
            Bul(c, "git tag -a v1.0 -m \"Release 1.0\" — аннотированный тег с автором, датой и сообщением. Лучше для релизов.");
            Bul(c, "git tag -d v1.0 — удаляет локальный тег. На сервере он останется, пока не удалите и там.");
            Bul(c, "git push origin v1.0 — отправляет один тег. git push --tags отправляет все.");
            Bul(c, "git fetch --tags — скачивает теги с сервера.");
            Bul(c, "git show v1.0 — показывает, на что указывает тег.");
            Note(c, "Тег — это наклейка на коммите. Он не двигается при новых коммитах, в отличие от ветки.");

            c = Ch(list, 17, "Указатель команд A-Z",
                "Остальные команды, по одной строке.\nПолное руководство: git help <command>.",
                HelpVisualKind.CommandIndex);
            H1(c, "Остальной инструментарий, от A до Z");
            P(c, "В главах выше объяснены команды, которыми пользуются чаще всего. Эта страница — указатель на всё остальное, что поставляется с Git. Каждая строка — напоминание, а не полный урок. Точные параметры смотрите в git help <command>.");
            H2(c, "A - B");
            Bul(c, "git add — положить изменения в индекс для следующего коммита.");
            Bul(c, "git am — применить патчи, пришедшие по почте.");
            Bul(c, "git apply — применить файл патча к рабочей папке.");
            Bul(c, "git archive — упаковать снимок репозитория в zip или tar.");
            Bul(c, "git bisect — двоичный поиск по истории, чтобы найти сломавший коммит.");
            Bul(c, "git blame — показать, кто последним менял каждую строку файла.");
            Bul(c, "git branch — список, создание, переименование и удаление веток.");
            Bul(c, "git bugreport — собрать сведения о системе и Git для отчёта об ошибке.");
            Bul(c, "git bundle — упаковать репозиторий в один файл для переноса без сети или резервной копии.");
            H2(c, "C - D");
            Bul(c, "git cat-file — показать тип, размер или содержимое сырого объекта Git.");
            Bul(c, "git check-attr — показать, какие атрибуты действуют для файла.");
            Bul(c, "git check-ignore — объяснить, почему файл игнорируется.");
            Bul(c, "git check-ref-format — проверить, допустимо ли имя ветки или тега.");
            Bul(c, "git checkout — старый способ переключения веток и восстановления файлов.");
            Bul(c, "git cherry — список коммитов одной ветки, которых нет в другой.");
            Bul(c, "git cherry-pick — скопировать коммит в текущую ветку.");
            Bul(c, "git clean — удалить неотслеживаемые файлы и папки.");
            Bul(c, "git clone — скопировать репозиторий с сервера.");
            Bul(c, "git column — выровнять вывод команды по колонкам.");
            Bul(c, "git commit — записать индекс как новый коммит.");
            Bul(c, "git commit-tree — вручную создать объект коммита из дерева.");
            Bul(c, "git config — читать и записывать настройки Git.");
            Bul(c, "git count-objects — показать, сколько места занимают loose-объекты.");
            Bul(c, "git credential — сохранить или стереть пароли и токены.");
            Bul(c, "git daemon — отдавать репозитории по простому протоколу только для чтения.");
            Bul(c, "git describe — назвать коммит через ближайший тег.");
            Bul(c, "git diff — сравнить файлы, индекс и коммиты.");
            Bul(c, "git difftool — открыть визуальную программу сравнения вместо консоли.");
            H2(c, "F - H");
            Bul(c, "git fetch — скачать коммиты и ветки, не меняя ваши файлы.");
            Bul(c, "git filter-branch — переписать большие куски истории. Старо и медленно; лучше filter-repo.");
            Bul(c, "git filter-repo — переписать историю и убрать большие или секретные файлы. Внешний инструмент.");
            Bul(c, "git for-each-ref — перебрать ветки, теги и другие ссылки с форматом вывода.");
            Bul(c, "git format-patch — превратить коммиты в файлы патчей для почты.");
            Bul(c, "git fsck — проверить репозиторий на сломанные или пропавшие объекты.");
            Bul(c, "git gc — почистить и сжать репозиторий. Запускается сам, но можно принудительно.");
            Bul(c, "git grep — искать текст или шаблон в отслеживаемых файлах.");
            Bul(c, "git gui — открыть встроенный графический интерфейс.");
            Bul(c, "git hash-object — вычислить хеш объекта для файла или текста.");
            Bul(c, "git help — открыть руководство по команде или теме.");
            Bul(c, "git hook — запустить скрипт-хук по имени.");
            H2(c, "I - M");
            Bul(c, "git init — создать новый репозиторий.");
            Bul(c, "git instaweb — открыть временный веб-просмотр репозитория.");
            Bul(c, "git log — показать историю коммитов.");
            Bul(c, "git lfs — работать с большими файлами через Git LFS. Внешний инструмент.");
            Bul(c, "git ls-files — список отслеживаемых файлов.");
            Bul(c, "git ls-remote — список ссылок на сервере без скачивания.");
            Bul(c, "git ls-tree — список файлов внутри дерева или коммита.");
            Bul(c, "git maintenance — запланировать фоновую чистку репозитория.");
            Bul(c, "git merge — влить другую ветку в текущую.");
            Bul(c, "git merge-base — найти общего предка двух коммитов.");
            Bul(c, "git mergetool — открыть визуальный инструмент разрешения конфликтов.");
            Bul(c, "git mktag — вручную создать объект тега.");
            Bul(c, "git mktree — создать дерево из списка файлов.");
            Bul(c, "git mv — переместить или переименовать файл и проиндексировать это.");
            H2(c, "N - R");
            Bul(c, "git name-rev — описать коммит через имя ветки или тега.");
            Bul(c, "git notes — прикрепить к коммиту дополнительный текст, не меняя его.");
            Bul(c, "git pack-objects — собрать сжатый pack-файл. Низкий уровень.");
            Bul(c, "git pack-refs — сжать файлы веток и тегов. Низкий уровень.");
            Bul(c, "git patch-id — вычислить стабильный id патча, полезно для поиска дублей.");
            Bul(c, "git prune — удалить недостижимые объекты.");
            Bul(c, "git prune-packed — удалить loose-объекты, уже лежащие в pack-файлах.");
            Bul(c, "git pull — скачать и влить удалённую ветку.");
            Bul(c, "git push — отправить локальные коммиты на сервер.");
            Bul(c, "git range-diff — сравнить две версии серии патчей.");
            Bul(c, "git rebase — проиграть коммиты на новой базе.");
            Bul(c, "git reflog — показать, где были ветки и HEAD.");
            Bul(c, "git remote — управлять адресами удалённых репозиториев.");
            Bul(c, "git repack — упаковать loose-объекты в сжатый pack.");
            Bul(c, "git replace — притвориться, что один объект — это другой. Для ремонта и экспериментов.");
            Bul(c, "git request-pull — подготовить просьбу забрать вашу ветку.");
            Bul(c, "git rerere — запоминать и повторно использовать разрешения конфликтов.");
            Bul(c, "git reset — сдвинуть указатель ветки и, если нужно, индекс и файлы.");
            Bul(c, "git restore — восстановить файлы или снять изменения с индекса.");
            Bul(c, "git revert — создать коммит, отменяющий другой коммит.");
            Bul(c, "git rev-list — список хешей коммитов с мощными фильтрами.");
            Bul(c, "git rev-parse — превратить имена и параметры в сырые хеши и пути.");
            H2(c, "S - T");
            Bul(c, "git send-email — отправить файлы патчей по почте.");
            Bul(c, "git shortlog — сводка коммитов по авторам.");
            Bul(c, "git show — показать один коммит, тег или объект.");
            Bul(c, "git show-branch — сравнить ветки в компактной схеме.");
            Bul(c, "git show-ref — список всех ссылок и их хешей.");
            Bul(c, "git sparse-checkout — выгрузить только часть большого репозитория.");
            Bul(c, "git stash — убрать незакоммиченные изменения в ящик.");
            Bul(c, "git status — показать состояние рабочей папки и индекса.");
            Bul(c, "git stripspace — убрать лишние пустые строки и комментарии. Низкий уровень.");
            Bul(c, "git submodule — держать один репозиторий внутри другого.");
            Bul(c, "git switch — переключаться между ветками.");
            Bul(c, "git symbolic-ref — прочитать или записать, на что указывает HEAD.");
            Bul(c, "git tag — список, создание и удаление тегов.");
            Bul(c, "git update-index — менять записи индекса напрямую. Низкий уровень.");
            Bul(c, "git update-ref — менять указатель ветки или тега напрямую. Низкий уровень.");
            H2(c, "V - Z");
            Bul(c, "git var — напечатать значения, которые использует Git, например редактор или личность.");
            Bul(c, "git verify-commit — проверить подпись коммита.");
            Bul(c, "git verify-tag — проверить подпись тега.");
            Bul(c, "git version — напечатать версию Git.");
            Bul(c, "git whatchanged — старая медленная форма git log --raw.");
            Bul(c, "git worktree — выгрузить несколько веток в отдельные папки одновременно.");
            Bul(c, "git write-tree — записать индекс как объект-дерево. Низкий уровень.");
            Note(c, "Plumbing-команды — низкоуровневые части, которыми пользуется сам Git. Обычно они не нужны, но это настоящие команды, и они есть в git help -a.");
            P(c, "Всё ещё не знаете, какая команда нужна? Сначала git status, потом git help <command>, потом ещё раз эта страница. Такой порядок решает большинство проблем.");

            return list;
        }
    }
}
