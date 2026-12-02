// C++ IPC Shared Memory and Raw Binary Communication
// For interoperability with Rust and Erlang
#include <windows.h>
#include <iostream>
#include <fstream>
#include <cstring>
#include <string>

// Create shared memory object (Windows API)
bool createSharedMemory(const char* name, size_t size, void** ppData) {
    HANDLE hMapping = CreateFileMappingA(
        INVALID_HANDLE_VALUE,
        NULL,
        PAGE_READWRITE,
        0,
        size,
        name);

    if (hMapping == NULL) {
        std::cerr << "CreateFileMapping failed (" << GetLastError() << ")" << std::endl;
        return false;
    }

    *ppData = MapViewOfFile(hMapping, FILE_MAP_ALL_ACCESS, 0, 0, size);
    if (*ppData == NULL) {
        std::cerr << "MapViewOfFile failed (" << GetLastError() << ")" << std::endl;
        CloseHandle(hMapping);
        return false;
    }

    CloseHandle(hMapping);
    return true;
}

void cleanupSharedMemory(void* pData) {
    UnmapViewOfFile(pData);
}

void writeSharedMemory(void* pData, const void* data, size_t size) {
    memcpy(pData, data, size);
}

void readSharedMemory(void* pData, void* buffer, size_t size) {
    memcpy(buffer, pData, size);
}

// Write raw binary data to file
bool writeBinary(const char* filename, const void* data, size_t size) {
    std::ofstream file(filename, std::ios::binary);
    if (!file.is_open()) {
        std::cerr << "Failed to open file for writing: " << filename << std::endl;
        return false;
    }
    file.write(static_cast<const char*>(data), size);
    file.close();
    return true;
}

// Read raw binary data from file
bool readBinary(const char* filename, void* buffer, size_t size) {
    std::ifstream file(filename, std::ios::binary);
    if (!file.is_open()) {
        std::cerr << "Failed to open file for reading: " << filename << std::endl;
        return false;
    }
    file.read(static_cast<char*>(buffer), size);
    file.close();
    return file.gcount() == static_cast<std::streamsize>(size);
}

// Platform-independent header format for shared memory
#pragma pack(push, 1)
typedef struct {
    int32_t     messageId;     // Message identifier
    int32_t     type;          // Message type
    int64_t     timestamp;     // Unix timestamp
    char        data[256];     // Payload data (raw binary)
} SharedMessageHeader;
#pragma pack(pop)

// Binary message header for Erlang term format compatibility
typedef struct {
    int32_t     magic;       // Magic number for format validation (0x464C4546 = "FLEF")
    int16_t     version;     // Version number
    int16_t     payloadLen;  // Length of following payload
} BinaryMessageHeader;

// Binary protocol example for Erlang compatibility
void exampleBinaryProtocol() {
    BinaryMessageHeader header{};
    header.magic = 0x464C4546;  // "FLEF" - format identifier
    header.version = 1;
    header.payloadLen = 16;

    // Write header + payload to binary file
    size_t totalSize = sizeof(BinaryMessageHeader) + header.payloadLen;
    char* buffer = new char[totalSize];
    memcpy(buffer, &header, sizeof(header));
    // Fill payload with sample data
    memset(buffer + sizeof(header), 0xAA, header.payloadLen);

    writeBinary("c:\\users\\adv\\documents\\protocol.bin", buffer, totalSize);
    delete[] buffer;
    std::cout << "Wrote binary protocol message" << std::endl;
}

// Main demonstration function
int main() {
    std::cout << "=== C++ IPC Communication Demo ===" << std::endl;
    std::cout << std::endl;

    // 1. Shared memory example
    std::cout << "1. Shared Memory IPC:" << std::endl;

    // 2. Raw binary example
    std::cout << std::endl << "2. Raw Binary Communication:" << std::endl;

    // 3. Binary protocol example
    std::cout << std::endl << "3. Binary Protocol (Erlang-compatible):" << std::endl;
    exampleBinaryProtocol();

    std::cout << std::endl << "=== Demo Complete ===" << std::endl;
    return 0;
}