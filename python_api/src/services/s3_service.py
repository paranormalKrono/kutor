# src/services/s3_service.py
import uuid
import boto3
from botocore.exceptions import ClientError
from src.config import get_settings

settings = get_settings()

# Синхронный клиент (для генерации ссылок это ок, операция быстрая)
s3_client = boto3.client(
    's3',
    endpoint_url=settings.S3_ENDPOINT,
    aws_access_key_id=settings.S3_ACCESS_KEY,
    aws_secret_access_key=settings.S3_SECRET_KEY,
    region_name='us-east-1'  # Заглушка для MinIO
)

class S3Service:
    @staticmethod
    def generate_presigned_url(
        storage_key: str, 
        mime_type: str, 
        expiration: int = 3600
    ) -> str:
        """Генерирует URL для PUT-запроса (загрузки файла)"""
        try:
            url = s3_client.generate_presigned_url(
                'put_object',
                Params={
                    'Bucket': settings.S3_BUCKET,
                    'Key': storage_key,
                    'ContentType': mime_type,
                    'ACL': 'public-read'  # Разрешаем публичный доступ
                },
                ExpiresIn=expiration
            )
            return url
        except ClientError as e:
            raise RuntimeError(f"S3 Error: {e}")

    @staticmethod
    def get_public_url(storage_key: str) -> str:
        """Возвращает прямую ссылку на файл"""
        # Если S3 публичный, можно просто склеить строку:
        return f"{settings.S3_PUBLIC_URL}/{settings.S3_BUCKET}/{storage_key}"
        # Иначе (для приватных бакетов):
        # return s3_client.generate_presigned_url('get_object', Params={'Bucket': settings.S3_BUCKET, 'Key': storage_key}, ExpiresIn=3600)