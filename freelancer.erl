%%--------------------------------------------------------------------
%% Erlang IPC Binary Communication
%% For interoperability with C++ and Rust
%% Implements the FLEF binary protocol compatible with the C++/Rust
%% BinaryMessageHeader struct (magic 0x464C4546 = "FLEF").
%%--------------------------------------------------------------------

-module(freelancer).

-export([
    encode_header/1,
    decode_header/1,
    encode_message/2,
    decode_message/1,
    write_binary_file/2,
    read_binary_file/1,
    demo/0
]).

-define(MAGIC, 16#464C4546).
-define(HEADER_SIZE, 8).

-record(binary_header, {
    magic       :: integer(),
    version     :: integer(),
    payload_len :: integer()
}).

encode_header(#binary_header{magic = Magic, version = Version, payload_len = PayloadLen}) ->
    <<Magic:32/little-unsigned-integer,
      Version:16/little-unsigned-integer,
      PayloadLen:16/little-unsigned-integer>>.

decode_header(<<Magic:32/little-unsigned-integer,
               Version:16/little-unsigned-integer,
               PayloadLen:16/little-unsigned-integer,
               _Rest/binary>>) ->
    #binary_header{magic = Magic, version = Version, payload_len = PayloadLen};
decode_header(<<Magic:32/little-unsigned-integer,
               Version:16/little-unsigned-integer,
               PayloadLen:16/little-unsigned-integer>>) ->
    #binary_header{magic = Magic, version = Version, payload_len = PayloadLen}.

encode_message(#binary_header{} = Header, Payload) when is_binary(Payload) ->
    HeaderBin = encode_header(Header),
    <<HeaderBin/binary, Payload/binary>>.

decode_message(Bin) ->
    <<HeaderBin:?HEADER_SIZE/binary, Rest/binary>> = Bin,
    Header = decode_header(HeaderBin),
    <<Payload:Header#binary_header.payload_len/binary, _Rest/binary>> = Rest,
    {Header, Payload}.

write_binary_file(Filename, Data) when is_binary(Data) ->
    file:write_file(Filename, Data).

read_binary_file(Filename) ->
    file:read_file(Filename).

demo() ->
    io:format("=== Erlang IPC Communication Demo ===\n"),
    io:format("\n"),
    io:format("1. Binary Protocol (FLEF format):\n"),
    Header = #binary_header{magic = ?MAGIC, version = 1, payload_len = 16},
    Payload = list_to_binary(lists:duplicate(16, 0xAA)),
    MessageBin = encode_message(Header, Payload),
    io:format("Encoded message size: ~p bytes\n", [byte_size(MessageBin)]),
    {DecodedHeader, DecodedPayload} = decode_message(MessageBin),
    io:format("Decoded header: magic=0x~4.16.0B, version=~p, payload_len=~p\n",
              [DecodedHeader#binary_header.magic,
               DecodedHeader#binary_header.version,
               DecodedHeader#binary_header.payload_len]),
    io:format("Decoded payload size: ~p bytes\n", [byte_size(DecodedPayload)]),
    Filename = "c:/users/adv/documents/protocol.bin",
    case write_binary_file(Filename, MessageBin) of
        ok -> io:format("Wrote binary protocol message to ~s\n", [Filename]);
        {error, Reason} -> io:format("Failed to write file: ~p\n", [Reason])
    end,
    io:format("\n"),
    io:format("=== Demo Complete ===\n").
