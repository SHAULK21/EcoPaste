import { Image } from "antd";
import type { FC } from "react";
import { useTranslation } from "react-i18next";
import type { PreferenceSetting } from "../../types/preferences";

interface SponsorQrControlProps {
  setting: PreferenceSetting;
}

interface ImagePreviewProps {
  alt: string;
  src: string;
}

export const SponsorQrControl: FC<SponsorQrControlProps> = (props) => {
  const { setting } = props;
  const { t } = useTranslation("preferences");

  if (setting.control.type !== "sponsorQr") return null;

  return <ImagePreview alt={t("about.sponsorQrAlt")} src="/sponsor-qr.png" />;
};

const ImagePreview: FC<ImagePreviewProps> = (props) => {
  const { alt, src } = props;

  return (
    <Image
      alt={alt}
      className="rounded-1 object-contain"
      height={96}
      preview={{ src }}
      src={src}
      width={96}
    />
  );
};
