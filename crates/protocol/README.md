# forest-protocol

Versioned client/node messages belong here. The scaffold provides a development
protocol version and node greeting metadata; it does not open network sockets.

Publication, region subscriptions, snapshot delivery, and error messages are
future additions. Authentication, ownership validation, and regional authority
must be explicit rather than inferred from a message's claimed author.
