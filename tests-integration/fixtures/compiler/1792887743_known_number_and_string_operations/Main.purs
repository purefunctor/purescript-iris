module Main where

import Prelude

foreign import observe :: forall value. String -> value -> value
foreign import readTrace :: Boolean -> Array String

numberAdd :: Number -> Number -> Number
numberAdd left right = left + right

numberSubtract :: Number -> Number -> Number
numberSubtract left right = left - right

numberMultiply :: Number -> Number -> Number
numberMultiply left right = left * right

numberDivide :: Number -> Number -> Number
numberDivide left right = left / right

numberSubtractGrouped :: Number -> Number -> Number -> Number
numberSubtractGrouped first second third = first - (second - third)

numberAddGrouped :: Number -> Number -> Number -> Number
numberAddGrouped first second third = first + (second + third)

stringAppend :: String -> String -> String
stringAppend left right = left <> right

stringAppendGrouped :: String -> String -> String -> String
stringAppendGrouped first second third = first <> second <> third

numberAddOrder :: Boolean -> Number
numberAddOrder _ = observe "left" 20.0 + observe "right" 22.0

partiallyAppliedDivide :: Number -> Number
partiallyAppliedDivide = div 1.0

partiallyAppliedAppend :: String -> String
partiallyAppliedAppend = append "prefix"

integerDivide :: Int -> Int -> Int
integerDivide left right = left / right

arrayAppend :: Array Int -> Array Int -> Array Int
arrayAppend left right = left <> right

genericAppend :: forall value. Semigroup value => value -> value -> value
genericAppend left right = left <> right

integerBoundary :: (Int -> Int) -> Int
integerBoundary f = (f 1 + 2147483647) + (2 + f 2)

separatedSum :: (Int -> Int) -> Int
separatedSum f = 2147483647 + (f 7 + (f 3 + 2))

separatedProduct :: (Int -> Int) -> Int
separatedProduct f = ((2147483647 * f 7) * f 3) * 2147483647

numberBoundary :: Number -> Number
numberBoundary x = (x + 1.0) + 1.0

numberLiterals :: Array Number
numberLiterals = [ 1.5 + 2.0, 1.5 - 2.0, (-1.5) * 0.0, 1.5 / 2.0, 1.0 / 0.0, 0.0 / 0.0 ]

numberComparisons :: Array Boolean
numberComparisons = [ 1.25 < 1.5, 1.0 == 1.00, (-0.0) /= 0.0, 0.1 + 0.2 == 0.3 ]

stringBoundary :: String -> String -> String
stringBoundary x y = (x <> "a") <> ("b" <> y)

stringFailure :: String -> (Int -> String) -> String
stringFailure x f = (x <> "a") <> ("b" <> f 1)
