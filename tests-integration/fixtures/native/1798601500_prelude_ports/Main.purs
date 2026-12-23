module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

numbers :: Array Number
numbers =
  [ 0.0, -0.0, 1.0, -1.5, 0.1, 0.2 + 0.1, 100.0, 1.0e21, 1.5e21, 123456789012345680000.0
  , 1.0e-6, 1.5e-7, 0.000001234, 5.0e-324, 1.7976931348623157e308, 1.0 / 0.0, -1.0 / 0.0
  , 0.0 / 0.0, 2.5e-5, 4294967296.0
  ]

main :: Effect Unit
main = do
  log (show numbers)
  log (show [ 'a', '\'', '\\', '\n', '\t', '\x07', '\x00', '\x1F', '\x7F', '"', '\xFFFF' ])
  log (show [ "plain", "quote \" and \\ slash", "line\nbreak", "\x01" <> "2", "\x01x", "tab\tbell\x07", "\x7F" ])
  log (show [ [ 1, 2 ], [], [ 3 ] ])
  log (show ([ 1, 2, 3 ] == [ 1, 2, 3 ]) <> show ([ 1, 2 ] == [ 1, 3 ]) <> show ([ 1 ] == [ 1, 2 ]))
  log (show (compare [ 1, 2 ] [ 1, 3 ]) <> show (compare [ 1, 2 ] [ 1 ]) <> show (compare [ "b" ] [ "a", "z" ]))
  log (show (map (_ * 2) [ 1, 2, 3 ]))
  log (show ([ (_ + 1), (_ * 10) ] <*> [ 1, 2 ]))
  log (show ([ 1, 2, 3 ] >>= \n -> [ n, n * 100 ]))
  log (show ([ "a" ] <> [] <> [ "b", "c" ] <> []))
  log (show [ top :: Int, bottom ] <> show [ top :: Char, bottom ] <> show [ top :: Number, bottom ])
  log (show [ true && false, true || false, not true, false || not false ])
  log (show [ degree (-7), degree (bottom :: Int), 7 `div` 2, 7 `mod` (-2) ])
