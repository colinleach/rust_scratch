# Instructions

In this exercise you will be processing lines from a log file.

Each log line is a string with the format `"[<LEVEL>]: <MESSAGE>"`, such as `"[ERROR]: Disk full"`.

There are three log levels:

- `INFO`
- `WARNING`
- `ERROR`

All strings in this exercise use only English letters, digits, spaces and punctuation.

## 1. Get the log level from a log line

Complete the function `log_level`.
It takes a log line, and returns its log level, in upper case as in the line:

```rust
log_level("[ERROR]: Invalid operation"); // => "ERROR"
```

The names of log levels can also occur in the message, where they mean nothing.

## 2. Get the message from a log line

Complete the function `message`.
It takes a log line, and returns its message, without any spaces or line breaks at the start and the end:

```rust
message("[ERROR]:  Invalid operation \n"); // => "Invalid operation"
```

The message can contain any characters, including more colons and brackets.

## 3. Reformat a log line

Complete the function `reformat`.
It takes a log line, and returns it with the message first, then the log level in lower case and in parentheses:

```rust
reformat("[INFO]: Operation completed"); // => "Operation completed (info)"
```

## 4. Convert to the short format

Another program reads logs in a shorter format, with a number in place of the log level, then a colon, then the message.
There is no space after the colon.

| Level     | Number |
| --------- | ------ |
| `INFO`    | 1      |
| `WARNING` | 2      |
| `ERROR`   | 3      |

Complete the function `short_format`.
It takes a log line, and returns it in the short format:

```rust
short_format("[ERROR]: Invalid operation"); // => "3:Invalid operation"
```
