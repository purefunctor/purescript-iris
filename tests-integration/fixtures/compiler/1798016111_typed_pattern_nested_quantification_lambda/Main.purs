module Main where

withRecord :: (forall a. { function :: a -> a }) -> String
withRecord = \(record :: { function :: forall a. a -> a }) -> record.function "ok"

result :: String
result = withRecord { function: \value -> value }
