import RiceMathFiniteFieldsCodes

let encoded = try FiniteFieldsCodes.run(.hammingEncode(r: 3, message: 5))
guard case let .unsigned(word) = encoded,
      case let .binary(decoded) = try FiniteFieldsCodes.run(.hammingDecode(r: 3, word: word ^ 4)) else {
    fatalError("Unexpected result type")
}
print("\(word) \(decoded.message) \(decoded.errors)")
do {
    _ = try FiniteFieldsCodes.run(.hammingEncode(r: 7, message: 1))
} catch let error as RiceMathError {
    print(error)
}
