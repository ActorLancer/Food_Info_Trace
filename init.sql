CREATE TABLE IF NOT EXISTS traceability_data (
    product_id VARCHAR(64) PRIMARY KEY,
    metadata_json JSON NOT NULL,
    onchain_metadata_hash VARCHAR(64) NOT NULL,
    blockchain_transaction_hash VARCHAR(64) NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
);

-- 数据库表：`traceability_data`

-- | 字段名                    | 类型            | 约束/说明                       |
-- |--------------------------|-----------------|----------------------------------|
-- | product_id               | VARCHAR/CHAR    | 主键，唯一（UNIQUE/PRIMARY KEY）|
-- | metadata_json            | JSON/TEXT       | 食品元数据（JSON 格式）         |
-- | onchain_metadata_hash    | VARCHAR/CHAR    | 链上元数据哈希                  |
-- | blockchain_transaction_hash | VARCHAR/CHAR | 区块链交易哈希                  |
-- | created_at               | DATETIME        | 创建时间                        |
-- | updated_at               | DATETIME        | 更新时间
