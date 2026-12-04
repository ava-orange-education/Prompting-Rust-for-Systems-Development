typedef struct hashtable hashtable_t;

hashtable_t* hashtable_create(size_t initial_capacity);
void hashtable_destroy(hashtable_t* table);
int hashtable_insert(hashtable_t* table, const char* key, void* value);
void* hashtable_get(hashtable_t* table, const char* key);
void* hashtable_remove(hashtable_t* table, const char* key);
