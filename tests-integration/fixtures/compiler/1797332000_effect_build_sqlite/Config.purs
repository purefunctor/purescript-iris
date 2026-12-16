module Config where

data DatabaseLocation = Memory | Path String

newtype Config = Config { databaseLocation :: DatabaseLocation }
