def process_items(items):
    i = 0
    while i < len(items):
        if should_remove(items[i]):
            del items[i]
        else:
            items[i] = transform(items[i])
            i += 1
    return items
