//! Tabla OUI (fabricante por prefijo MAC). Incluye los prefijos más habituales en redes domésticas.
//! Si un prefijo no está en la tabla se devuelve "Desconocido" (o "MAC aleatoria" si es localmente administrada).

const TABLE: &[(u32, &str)] = &[
    // Apple
    (0x001B63, "Apple"), (0x001EC2, "Apple"), (0x001FF3, "Apple"), (0x0023DF, "Apple"),
    (0x002500, "Apple"), (0x0026BB, "Apple"), (0x28CFE9, "Apple"), (0x3C0754, "Apple"),
    (0x406C8F, "Apple"), (0x60334B, "Apple"), (0x784F43, "Apple"), (0x8C8590, "Apple"),
    (0xA45E60, "Apple"), (0xAC87A3, "Apple"), (0xB8E856, "Apple"), (0xD0034B, "Apple"),
    (0xDC2B2A, "Apple"), (0xF01898, "Apple"), (0xF45C89, "Apple"), (0x7CD1C3, "Apple"),
    (0x8866A5, "Apple"), (0x9C35EB, "Apple"), (0x040CCE, "Apple"), (0x843835, "Apple"),
    (0xF0B479, "Apple"), (0x68AB1E, "Apple"), (0x5CF938, "Apple"), (0x2CF0A2, "Apple"),
    // Samsung
    (0x0012FB, "Samsung"), (0x001A8A, "Samsung"), (0x002119, "Samsung"), (0x08373D, "Samsung"),
    (0x101DC0, "Samsung"), (0x1C5A6B, "Samsung"), (0x206432, "Samsung"), (0x2CAE2B, "Samsung"),
    (0x301966, "Samsung"), (0x342387, "Samsung"), (0x38AA3C, "Samsung"), (0x3C5AB4, "Samsung"),
    (0x400E85, "Samsung"), (0x444E1A, "Samsung"), (0x485A3D, "Samsung"), (0x5001BB, "Samsung"),
    (0x5C0A5B, "Samsung"), (0x606BBD, "Samsung"), (0x68EBAE, "Samsung"), (0x6C2F2C, "Samsung"),
    (0x70F927, "Samsung"), (0x781C5A, "Samsung"), (0x8425DB, "Samsung"), (0x88329B, "Samsung"),
    (0x8C7712, "Samsung"), (0x94350A, "Samsung"), (0x9852B1, "Samsung"), (0x9CD36D, "Samsung"),
    (0xA02195, "Samsung"), (0xA4EBD3, "Samsung"), (0xAC5F3E, "Samsung"), (0xB0DF3A, "Samsung"),
    (0xB479A7, "Samsung"), (0xBC1485, "Samsung"), (0xC0BDD1, "Samsung"), (0xC4576E, "Samsung"),
    (0xCC07AB, "Samsung"), (0xD022BE, "Samsung"), (0xD487D8, "Samsung"), (0xD857EF, "Samsung"),
    (0xDC7144, "Samsung"), (0xE440E2, "Samsung"), (0xE8508B, "Samsung"), (0xEC1F72, "Samsung"),
    (0xF025B7, "Samsung"), (0xF40E22, "Samsung"), (0xF8042E, "Samsung"), (0xFC0012, "Samsung"),
    // Xiaomi
    (0x009EC8, "Xiaomi"), (0x0C1DAF, "Xiaomi"), (0x102AB3, "Xiaomi"), (0x14F65A, "Xiaomi"),
    (0x185936, "Xiaomi"), (0x2082C0, "Xiaomi"), (0x286C07, "Xiaomi"), (0x34CE00, "Xiaomi"),
    (0x3C4711, "Xiaomi"), (0x40313C, "Xiaomi"), (0x50642B, "Xiaomi"), (0x584498, "Xiaomi"),
    (0x640980, "Xiaomi"), (0x64B473, "Xiaomi"), (0x742344, "Xiaomi"), (0x7802F8, "Xiaomi"),
    (0x7C1DD9, "Xiaomi"), (0x84EB18, "Xiaomi"), (0x8CBEBE, "Xiaomi"), (0x98FAE3, "Xiaomi"),
    (0x9C99A0, "Xiaomi"), (0xA086C6, "Xiaomi"), (0xA4DA22, "Xiaomi"), (0xACC1EE, "Xiaomi"),
    (0xB0E235, "Xiaomi"), (0xB40F3B, "Xiaomi"), (0xC40ACB, "Xiaomi"), (0xCC9EA2, "Xiaomi"),
    (0xD4970B, "Xiaomi"), (0xE0DCFF, "Xiaomi"), (0xE4AAEC, "Xiaomi"), (0xF0B429, "Xiaomi"),
    (0xF48B32, "Xiaomi"), (0xF8A45F, "Xiaomi"), (0xFC64BA, "Xiaomi"), (0x28E31F, "Xiaomi"),
    // Huawei
    (0x00E0FC, "Huawei"), (0x04BD70, "Huawei"), (0x0819A6, "Huawei"), (0x0C37DC, "Huawei"),
    (0x104780, "Huawei"), (0x18C58A, "Huawei"), (0x20F3A3, "Huawei"), (0x2469A5, "Huawei"),
    (0x283CE4, "Huawei"), (0x2CAB00, "Huawei"), (0x30D17E, "Huawei"), (0x346BD3, "Huawei"),
    (0x38BC1A, "Huawei"), (0x3CDFBD, "Huawei"), (0x404D8E, "Huawei"), (0x446EE5, "Huawei"),
    (0x4846FB, "Huawei"), (0x4C1FCC, "Huawei"), (0x509F27, "Huawei"), (0x548998, "Huawei"),
    (0x582AF7, "Huawei"), (0x5CB395, "Huawei"), (0x60DE44, "Huawei"), (0x643E8C, "Huawei"),
    (0x68A0F6, "Huawei"), (0x6C92BF, "Huawei"), (0x7054F5, "Huawei"), (0x74882A, "Huawei"),
    (0x78D752, "Huawei"), (0x7C6097, "Huawei"), (0x80FB06, "Huawei"), (0x84A8E4, "Huawei"),
    (0x8853D4, "Huawei"), (0x8C0C90, "Huawei"), (0x90671C, "Huawei"), (0x94049C, "Huawei"),
    (0x98E7F4, "Huawei"), (0x9C28EF, "Huawei"), (0xA08CF8, "Huawei"), (0xA49947, "Huawei"),
    (0xA8C83A, "Huawei"), (0xAC4E91, "Huawei"), (0xB05B67, "Huawei"), (0xB41513, "Huawei"),
    (0xB808D7, "Huawei"), (0xBC25E0, "Huawei"), (0xC07009, "Huawei"), (0xC40528, "Huawei"),
    (0xC894BB, "Huawei"), (0xCC53B5, "Huawei"), (0xD02DB3, "Huawei"), (0xD46AA8, "Huawei"),
    (0xD8490B, "Huawei"), (0xDCD2FC, "Huawei"), (0xE0247F, "Huawei"), (0xE4C2D1, "Huawei"),
    (0xE8088B, "Huawei"), (0xEC233D, "Huawei"), (0xF04347, "Huawei"), (0xF4559C, "Huawei"),
    (0xF80113, "Huawei"), (0xFC48EF, "Huawei"),
    // TP-Link
    (0x002719, "TP-Link"), (0x1027F5, "TP-Link"), (0x14CC20, "TP-Link"), (0x18A6F7, "TP-Link"),
    (0x1C61B4, "TP-Link"), (0x282CB2, "TP-Link"), (0x30DE4B, "TP-Link"), (0x34E894, "TP-Link"),
    (0x3C846A, "TP-Link"), (0x40169F, "TP-Link"), (0x503EAA, "TP-Link"), (0x50C7BF, "TP-Link"),
    (0x54AF97, "TP-Link"), (0x584120, "TP-Link"), (0x5C63BF, "TP-Link"), (0x6032B1, "TP-Link"),
    (0x645601, "TP-Link"), (0x68FF7B, "TP-Link"), (0x6C5AB0, "TP-Link"), (0x74DA88, "TP-Link"),
    (0x788CB5, "TP-Link"), (0x7C8BCA, "TP-Link"), (0x8416F9, "TP-Link"), (0x8C210A, "TP-Link"),
    (0x90F652, "TP-Link"), (0x940C6D, "TP-Link"), (0x98DAC4, "TP-Link"), (0x9CA2F4, "TP-Link"),
    (0xA040A0, "TP-Link"), (0xA42BB0, "TP-Link"), (0xAC84C6, "TP-Link"), (0xB04E26, "TP-Link"),
    (0xB4B024, "TP-Link"), (0xB8A386, "TP-Link"), (0xBC4699, "TP-Link"), (0xC025E9, "TP-Link"),
    (0xC46E1F, "TP-Link"), (0xC4E984, "TP-Link"), (0xC80E14, "TP-Link"), (0xCC32E5, "TP-Link"),
    (0xD0768F, "TP-Link"), (0xD46E0E, "TP-Link"), (0xD80D17, "TP-Link"), (0xDC6279, "TP-Link"),
    (0xE4C32A, "TP-Link"), (0xE894F6, "TP-Link"), (0xEC086B, "TP-Link"), (0xF09FC2, "TP-Link"),
    (0xF4EC38, "TP-Link"), (0xF8D111, "TP-Link"), (0xFCECDA, "TP-Link"),
    // Cisco
    (0x001AA1, "Cisco"), (0x001B0C, "Cisco"), (0x001C0E, "Cisco"), (0x001D45, "Cisco"),
    (0x001E13, "Cisco"), (0x001F6C, "Cisco"), (0x002290, "Cisco"), (0x00235E, "Cisco"),
    (0x002414, "Cisco"), (0x002545, "Cisco"), (0x00260B, "Cisco"), (0x081F71, "Cisco"),
    (0x0C2724, "Cisco"), (0x108CCF, "Cisco"), (0x1CDF0F, "Cisco"), (0x203706, "Cisco"),
    (0x24B657, "Cisco"), (0x2C3F38, "Cisco"), (0x30F70D, "Cisco"), (0x34DBFD, "Cisco"),
    (0x40F4EC, "Cisco"), (0x44ADD9, "Cisco"), (0x4C4E35, "Cisco"), (0x5067AE, "Cisco"),
    (0x58971E, "Cisco"), (0x5CF9DD, "Cisco"), (0x64F69D, "Cisco"), (0x687F74, "Cisco"),
    (0x6C2056, "Cisco"), (0x706BB9, "Cisco"), (0x74A02F, "Cisco"), (0x78DA6E, "Cisco"),
    (0x7CAD74, "Cisco"), (0x8478AC, "Cisco"), (0x885A92, "Cisco"), (0x8C604F, "Cisco"),
    (0x9055DE, "Cisco"), (0x94D469, "Cisco"), (0x985FD3, "Cisco"), (0x9C57AD, "Cisco"),
    (0xA03D6F, "Cisco"), (0xA46C2A, "Cisco"), (0xA89D21, "Cisco"), (0xACF2C5, "Cisco"),
    (0xB07D47, "Cisco"), (0xB0AA77, "Cisco"), (0xB41489, "Cisco"), (0xB8BEBF, "Cisco"),
    (0xBC1665, "Cisco"), (0xC067AF, "Cisco"), (0xC4143C, "Cisco"), (0xC47D4F, "Cisco"),
    (0xC84C75, "Cisco"), (0xCCD8C1, "Cisco"), (0xD0574C, "Cisco"), (0xD4AD71, "Cisco"),
    (0xD8B190, "Cisco"), (0xDC7B94, "Cisco"), (0xE02F6D, "Cisco"), (0xE4C722, "Cisco"),
    (0xE8B748, "Cisco"), (0xEC4476, "Cisco"), (0xF02929, "Cisco"), (0xF40F1B, "Cisco"),
    (0xF80BCB, "Cisco"), (0xFC5B39, "Cisco"),
    // Intel
    (0x001B21, "Intel"), (0x001E64, "Intel"), (0x001E67, "Intel"), (0x00215C, "Intel"),
    (0x00216A, "Intel"), (0x0022FA, "Intel"), (0x0022FB, "Intel"), (0x0024D6, "Intel"),
    (0x0024D7, "Intel"), (0x0026C6, "Intel"), (0x0026C7, "Intel"), (0x002710, "Intel"),
    (0x081196, "Intel"), (0x0C7A15, "Intel"), (0x0C8BFD, "Intel"), (0x1002B5, "Intel"),
    (0x100BA9, "Intel"), (0x104A7D, "Intel"), (0x183DA2, "Intel"), (0x1C1B0D, "Intel"),
    (0x1C697A, "Intel"), (0x2016B9, "Intel"), (0x24FD52, "Intel"), (0x28B2BD, "Intel"),
    (0x302432, "Intel"), (0x340286, "Intel"), (0x3413E8, "Intel"), (0x3CA9F4, "Intel"),
    (0x3CF011, "Intel"), (0x4025C2, "Intel"), (0x448500, "Intel"), (0x484520, "Intel"),
    (0x4851B7, "Intel"), (0x4C3488, "Intel"), (0x5076AF, "Intel"), (0x54271E, "Intel"),
    (0x58946B, "Intel"), (0x5C514F, "Intel"), (0x5CE0C5, "Intel"), (0x6036DD, "Intel"),
    (0x605718, "Intel"), (0x606720, "Intel"), (0x644ED7, "Intel"), (0x6805CA, "Intel"),
    (0x681729, "Intel"), (0x6C8814, "Intel"), (0x701CE7, "Intel"), (0x74E5F9, "Intel"),
    (0x78929C, "Intel"), (0x7C5CF8, "Intel"), (0x7C7A91, "Intel"), (0x801934, "Intel"),
    (0x843A4B, "Intel"), (0x84EF18, "Intel"), (0x887873, "Intel"), (0x8C1645, "Intel"),
    (0x8C34FD, "Intel"), (0x90489A, "Intel"), (0x94652D, "Intel"), (0x984FEE, "Intel"),
    (0x9CB6D0, "Intel"), (0xA0369F, "Intel"), (0xA0A8CD, "Intel"), (0xA434D9, "Intel"),
    (0xA44E31, "Intel"), (0xA86BAD, "Intel"), (0xAC7BA1, "Intel"), (0xB06EBF, "Intel"),
    (0xB46BFC, "Intel"), (0xB808CF, "Intel"), (0xB8AEED, "Intel"), (0xBC0F64, "Intel"),
    (0xC03FD5, "Intel"), (0xC82158, "Intel"), (0xC8F750, "Intel"), (0xCC2F71, "Intel"),
    (0xD0577B, "Intel"), (0xD8FC93, "Intel"), (0xDC1A01, "Intel"), (0xDC5360, "Intel"),
    (0xE4A471, "Intel"), (0xE4B318, "Intel"), (0xE82A44, "Intel"), (0xE8B1FC, "Intel"),
    (0xEC0D9A, "Intel"), (0xF0DEF1, "Intel"), (0xF48C50, "Intel"), (0xF81654, "Intel"),
    (0xF8633F, "Intel"), (0xFCF8AE, "Intel"),
    // Espressif (IoT, enchufes, bombillas, cámaras...)
    (0x240AC4, "Espressif"), (0x2462AB, "Espressif"), (0x246F28, "Espressif"), (0x2CF432, "Espressif"),
    (0x30AEA4, "Espressif"), (0x3C6105, "Espressif"), (0x3C71BF, "Espressif"), (0x409151, "Espressif"),
    (0x441793, "Espressif"), (0x483FDA, "Espressif"), (0x4C11AE, "Espressif"), (0x500291, "Espressif"),
    (0x545AA6, "Espressif"), (0x58BF25, "Espressif"), (0x5CCF7F, "Espressif"), (0x600194, "Espressif"),
    (0x68C63A, "Espressif"), (0x7C9EBD, "Espressif"), (0x807D3A, "Espressif"), (0x840D8E, "Espressif"),
    (0x84CCA8, "Espressif"), (0x84F3EB, "Espressif"), (0x8CAAB5, "Espressif"), (0x9097D5, "Espressif"),
    (0x94B97E, "Espressif"), (0x98CDAC, "Espressif"), (0x9C9C1F, "Espressif"), (0xA020A6, "Espressif"),
    (0xA4CF12, "Espressif"), (0xA8488A, "Espressif"), (0xAC67B2, "Espressif"), (0xB4E62D, "Espressif"),
    (0xB8F009, "Espressif"), (0xBCDDA2, "Espressif"), (0xC44F33, "Espressif"), (0xC82B96, "Espressif"),
    (0xCC50E3, "Espressif"), (0xD48AFC, "Espressif"), (0xD8A01D, "Espressif"), (0xD8BFC0, "Espressif"),
    (0xDC4F22, "Espressif"), (0xE09806, "Espressif"), (0xE868E7, "Espressif"), (0xE8DB84, "Espressif"),
    (0xECFABC, "Espressif"), (0xF008D1, "Espressif"), (0xF4CFA2, "Espressif"), (0xFCF5C4, "Espressif"),
    // Raspberry Pi
    (0xB827EB, "Raspberry Pi"), (0xDCA632, "Raspberry Pi"), (0xE45F01, "Raspberry Pi"),
    (0x28CDC1, "Raspberry Pi"), (0xD83ADD, "Raspberry Pi"), (0x2CCF67, "Raspberry Pi"),
    // Sony
    (0x0013A9, "Sony"), (0x001A80, "Sony"), (0x001D0D, "Sony"), (0x001FA7, "Sony"),
    (0x00248D, "Sony"), (0x080046, "Sony"), (0x0CFE45, "Sony"), (0x185A58, "Sony"),
    (0x203B69, "Sony"), (0x280DFC, "Sony"), (0x2C54CF, "Sony"), (0x30F9ED, "Sony"),
    (0x3476C5, "Sony"), (0x3C0771, "Sony"), (0x402BA9, "Sony"), (0x44D4E0, "Sony"),
    (0x4CBC98, "Sony"), (0x544249, "Sony"), (0x5CB524, "Sony"), (0x64B853, "Sony"),
    (0x68D976, "Sony"), (0x6C0E0D, "Sony"), (0x78843C, "Sony"), (0x7C96D2, "Sony"),
    (0x841715, "Sony Interactive Entertainment"), (0x8C64A2, "Sony"), (0x943AF0, "Sony"),
    (0x985AEB, "Sony"), (0xA0E453, "Sony"), (0xA8E3EE, "Sony"), (0xAC9B0A, "Sony"),
    (0xB00594, "Sony"), (0xB4527E, "Sony"), (0xB8F934, "Sony"), (0xBC60A7, "Sony"),
    (0xC43CB0, "Sony"), (0xC863F1, "Sony"), (0xCC988B, "Sony"), (0xD05162, "Sony"),
    (0xD43D39, "Sony"), (0xD8D43C, "Sony"), (0xDCA904, "Sony"), (0xE0AE5E, "Sony"),
    (0xE839DF, "Sony"), (0xEC0ED6, "Sony"), (0xF0BF97, "Sony"), (0xF4BA97, "Sony"),
    (0xF8D0AC, "Sony"), (0xFC0C45, "Sony"),
    // Microsoft
    (0x0003FF, "Microsoft"), (0x000D3A, "Microsoft"), (0x00125A, "Microsoft"), (0x00155D, "Microsoft"),
    (0x0017FA, "Microsoft"), (0x001DD8, "Microsoft"), (0x002248, "Microsoft"), (0x0025AE, "Microsoft"),
    (0x0050F2, "Microsoft"), (0x2059A0, "Microsoft"), (0x281878, "Microsoft"), (0x5882A8, "Microsoft"),
    (0x6045BD, "Microsoft"), (0x7C1E52, "Microsoft"), (0x7CED8D, "Microsoft"), (0x9CAA1B, "Microsoft"),
    (0xA89CED, "Microsoft"), (0xACDE48, "Microsoft"), (0xB831B5, "Microsoft"), (0xBC8385, "Microsoft"),
    (0xC0335E, "Microsoft"), (0xC83F26, "Microsoft"), (0xD48F33, "Microsoft"), (0xDCB4C4, "Microsoft"),
    (0xE0CB4E, "Microsoft"), (0xE89A8F, "Microsoft"),
    // LG
    (0x001C62, "LG"), (0x001E75, "LG"), (0x001F6B, "LG"), (0x0021FB, "LG"), (0x002483, "LG"),
    (0x0026E2, "LG"), (0x10683F, "LG"), (0x2021A5, "LG"), (0x2C54CF, "LG"), (0x344DF7, "LG"),
    (0x3C2C94, "LG"), (0x40B0FA, "LG"), (0x485929, "LG"), (0x505527, "LG"), (0x5856E8, "LG"),
    (0x6400F1, "LG"), (0x6CD68A, "LG"), (0x700514, "LG"), (0x883C1C, "LG"), (0x8C3AE3, "LG"),
    (0x98D6F7, "LG"), (0xA039F7, "LG"), (0xA816B2, "LG"), (0xB4E62A, "LG"), (0xB8AB62, "LG"),
    (0xC4366C, "LG"), (0xC80210, "LG"), (0xCC2D1B, "LG"), (0xD05349, "LG"), (0xE892A4, "LG"),
    (0xF80CF3, "LG"), (0xFC5A1D, "LG"),
    // Philips
    (0x001CBF, "Philips"), (0x001DF6, "Philips"), (0x00212E, "Philips"), (0x080027, "Philips"),
    (0x10A9B2, "Philips"), (0x1C5A3E, "Philips"), (0x283958, "Philips"), (0x30B5C2, "Philips"),
    (0x38D4D0, "Philips"), (0x440049, "Philips"), (0x4C494F, "Philips"), (0x544E0C, "Philips"),
    (0x60A4D0, "Philips"), (0x6C5AB5, "Philips"), (0x74C9A3, "Philips"), (0x8825EA, "Philips"),
    (0x9060F1, "Philips"), (0x9C5CF9, "Philips"), (0xA4E7E4, "Philips"), (0xB0F893, "Philips"),
    (0xC0D962, "Philips"), (0xCCB64C, "Philips"), (0xD8D4E6, "Philips"), (0xE4F4C6, "Philips"),
    (0xF4F5D8, "Philips"), (0xFCE8EB, "Philips"),
    // Nintendo
    (0x0009BF, "Nintendo"), (0x001656, "Nintendo"), (0x0017AB, "Nintendo"), (0x001BEA, "Nintendo"),
    (0x001CBE, "Nintendo"), (0x001E35, "Nintendo"), (0x001F32, "Nintendo"), (0x002147, "Nintendo"),
    (0x002444, "Nintendo"), (0x002659, "Nintendo"), (0x002709, "Nintendo"), (0x182A7B, "Nintendo"),
    (0x34AF2C, "Nintendo"), (0x40D28A, "Nintendo"), (0x58BDD3, "Nintendo"), (0x5C521E, "Nintendo"),
    (0x78A2A0, "Nintendo"), (0x8CCDE8, "Nintendo"), (0x9458CB, "Nintendo"), (0x98B6E9, "Nintendo"),
    (0x9CE635, "Nintendo"), (0xA45C27, "Nintendo"), (0xB8AE6E, "Nintendo"), (0xCC9E00, "Nintendo"),
    (0xE00C7F, "Nintendo"), (0xE84ECE, "Nintendo"),
    // Impresoras
    (0x000121, "HP"), (0x001083, "HP"), (0x001A4B, "HP"), (0x001E0B, "HP"), (0x001F29, "HP"),
    (0x002264, "HP"), (0x0025B3, "HP"), (0x00306E, "HP"), (0x1062EB, "HP"), (0x3464A9, "HP"),
    (0x3C4A92, "HP"), (0x40A8F0, "HP"), (0x6CC217, "HP"), (0x80C16E, "HP"), (0x9457A5, "HP"),
    (0x9C8E99, "HP"), (0xA0481C, "HP"), (0xB05ADA, "HP"), (0xC8D3FF, "HP"), (0xD07E35, "HP"),
    (0xEC9A74, "HP"), (0xF0921C, "HP"), (0x001E0F, "Brother"), (0x008077, "Brother"),
    (0x30055C, "Brother"), (0x440B59, "Brother"), (0x0080E4, "Canon"), (0x180C77, "Canon"),
    (0x2C9EFC, "Canon"), (0x446D57, "Canon"), (0x9C0A0C, "Canon"), (0x000048, "Epson"),
    (0x0026AB, "Epson"), (0x44D244, "Epson"), (0x64EB8C, "Epson"), (0x9CAED3, "Epson"),
    (0xA4EE57, "Epson"), (0xAC1826, "Epson"), (0xD4A2CD, "Epson"), (0x0000AA, "Xerox"),
    (0x9C934E, "Xerox"), (0x0000F0, "Samsung"), (0x30CBF8, "Samsung"), (0x5C77D0, "Lexmark"),
    (0x008033, "Lexmark"), (0x0011AA, "Lexmark"),
    // ASUS, MSI, Gigabyte, Dell, Lenovo, Acer, Realtek, Google, Amazon, Roku, Intel/otros
    (0x0011D8, "ASUS"), (0x001BFC, "ASUS"), (0x001E8C, "ASUS"), (0x002215, "ASUS"), (0x00248C, "ASUS"),
    (0x002618, "ASUS"), (0x08606E, "ASUS"), (0x107B44, "ASUS"), (0x14DDA9, "ASUS"), (0x1831BF, "ASUS"),
    (0x1C872C, "ASUS"), (0x20CF30, "ASUS"), (0x2C4D54, "ASUS"), (0x305A3A, "ASUS"), (0x382C4A, "ASUS"),
    (0x3C7C3F, "ASUS"), (0x40167E, "ASUS"), (0x4C764D, "ASUS"), (0x50465D, "ASUS"), (0x54A050, "ASUS"),
    (0x60A44C, "ASUS"), (0x704D7B, "ASUS"), (0x74D02B, "ASUS"), (0x7824AF, "ASUS"), (0x88D7F6, "ASUS"),
    (0x9C5C8E, "ASUS"), (0xA85E45, "ASUS"), (0xAC220B, "ASUS"), (0xB06EBF, "ASUS"), (0xBCAEC5, "ASUS"),
    (0xC86000, "ASUS"), (0xD017C2, "ASUS"), (0xD850E6, "ASUS"), (0xE03F49, "ASUS"), (0xEC9A0C, "ASUS"),
    (0xF0761C, "ASUS"), (0xF832E4, "ASUS"), (0xFC3497, "ASUS"),
    (0x0021B7, "Lexmark"), (0x001D92, "Micro-Star"), (0x00219B, "Dell"), (0x002219, "Dell"),
    (0x0024E8, "Dell"), (0x00265E, "Dell"), (0x14FEB5, "Dell"), (0x1866DA, "Dell"), (0x18A99B, "Dell"),
    (0x246E96, "Dell"), (0x2C600C, "Dell"), (0x3C2C30, "Dell"), (0x44A842, "Dell"), (0x509A4C, "Dell"),
    (0x549F35, "Dell"), (0x5C260A, "Dell"), (0x64006A, "Dell"), (0x6C2B59, "Dell"), (0x782BCB, "Dell"),
    (0x842B2B, "Dell"), (0x8C04BA, "Dell"), (0x90B11C, "Dell"), (0x9840BB, "Dell"), (0xA41F72, "Dell"),
    (0xB083FE, "Dell"), (0xB4E10F, "Dell"), (0xBC305B, "Dell"), (0xC81F66, "Dell"), (0xD067E5, "Dell"),
    (0xD4AE52, "Dell"), (0xD4BED9, "Dell"), (0xE0DB55, "Dell"), (0xECF4BB, "Dell"), (0xF04DA2, "Dell"),
    (0xF48E38, "Dell"), (0xF8B156, "Dell"), (0xF8CAB0, "Dell"), (0xF8DB88, "Dell"),
    (0x00126F, "Lenovo"), (0x00215D, "Lenovo"), (0x002556, "Lenovo"), (0x0894EF, "Lenovo"),
    (0x0C9BCE, "Lenovo"), (0x1090FC, "Lenovo"), (0x182032, "Lenovo"), (0x1C4BD6, "Lenovo"),
    (0x20F1B0, "Lenovo"), (0x28D244, "Lenovo"), (0x300022, "Lenovo"), (0x34797C, "Lenovo"),
    (0x3C91E0, "Lenovo"), (0x40B076, "Lenovo"), (0x44B3E0, "Lenovo"), (0x506E45, "Lenovo"),
    (0x54126B, "Lenovo"), (0x605718, "Lenovo"), (0x68F728, "Lenovo"), (0x6C24AD, "Lenovo"),
    (0x74E5F9, "Lenovo"), (0x7C7A3E, "Lenovo"), (0x80FA5B, "Lenovo"), (0x8C1645, "Lenovo"),
    (0x90FBAE, "Lenovo"), (0x98FA9B, "Lenovo"), (0xA0D4A5, "Lenovo"), (0xA4F3C1, "Lenovo"),
    (0xAC7BA1, "Lenovo"), (0xB0C090, "Lenovo"), (0xB4A9FC, "Lenovo"), (0xB8EE65, "Lenovo"),
    (0xBC1485, "Lenovo"), (0xC0D3C0, "Lenovo"), (0xC8A2FA, "Lenovo"), (0xCC0DE9, "Lenovo"),
    (0xD0DF9A, "Lenovo"), (0xD4A9F2, "Lenovo"), (0xD8D53E, "Lenovo"), (0xE0C9EA, "Lenovo"),
    (0xE4A471, "Lenovo"), (0xE86A64, "Lenovo"), (0xEC13DB, "Lenovo"), (0xF0B479, "Lenovo"),
    (0xF40F24, "Lenovo"), (0xF8A963, "Lenovo"), (0xFCDBB3, "Lenovo"),
    (0x001B38, "Acer"), (0x002268, "Acer"), (0x08E1E8, "Acer"), (0x106910, "Acer"),
    (0x1C9B4F, "Acer"), (0x202B20, "Acer"), (0x2C2717, "Acer"), (0x3C97AE, "Acer"),
    (0x448500, "Acer"), (0x5CB3F7, "Acer"), (0x6045CB, "Acer"), (0x704AA6, "Acer"),
    (0x7C7A91, "Acer"), (0x8465A9, "Acer"), (0x90FBAE, "Acer"), (0xA0E4A5, "Acer"),
    (0xB4B686, "Acer"), (0xC0F8DA, "Acer"), (0xD4BED9, "Acer"), (0xE0A30C, "Acer"),
    (0xEC2149, "Acer"), (0xF48C50, "Acer"), (0xF8A963, "Acer"),
    (0x00E04C, "Realtek"), (0x52540C, "Realtek"), (0x5C515F, "Realtek"), (0xEC5B3D, "Realtek"),
    (0x00E04C, "Realtek"),
    (0xF4F5D8, "Google"), (0x3C286D, "Google"), (0x1CF29A, "Google"), (0x6466B3, "Google"),
    (0x9C4FCF, "Google"), (0x4801C0, "Google"), (0x54F594, "Google"), (0xD86C63, "Google"),
    (0x6C3D3B, "Google"), (0xF0EF86, "Google"), (0xF4F5E8, "Google"), (0x100E7E, "Google"),
    (0x34D2C4, "Google"), (0x44783E, "Google"), (0x8C1F64, "Google"),
    (0x44CC34, "Amazon"), (0x4C1744, "Amazon"), (0x68370E, "Amazon"), (0x74C246, "Amazon"),
    (0x84D6D0, "Amazon"), (0xAC63BE, "Amazon"), (0xB47C9C, "Amazon"), (0xCC9EA2, "Amazon"),
    (0xFC65DE, "Amazon"), (0x68544D, "Amazon"), (0x0C47C9, "Amazon"),
    (0x000D93, "Roku"), (0x0830D0, "Roku"), (0x20B4E4, "Roku"), (0x784178, "Roku"),
    (0x8C3B32, "Roku"), (0xAC3A7A, "Roku"), (0xB0A737, "Roku"), (0xB83E59, "Roku"),
    (0xC83A6B, "Roku"), (0xCC6DA0, "Roku"), (0xD046B0, "Roku"), (0xD8043A, "Roku"),
    (0xDC3A5E, "Roku"), (0xCC6DA0, "Roku"),
    (0x001A11, "Google"), (0x0024E4, "Xiaomi"), (0x0016CB, "Apple"), (0x001451, "Apple"),
    (0x002608, "Apple"), (0x001CB3, "Apple"), (0x0019E3, "Apple"), (0x0017F2, "Apple"),
];

/// Normaliza una MAC a "AA:BB:CC:DD:EE:FF". Acepta "-" y ":" como separadores.
pub fn normalize_mac(mac: &str) -> Option<String> {
    let hex: String = mac
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_uppercase();
    if hex.len() != 12 {
        return None;
    }
    let mut out = String::with_capacity(17);
    for (i, chunk) in hex.as_bytes().chunks(2).enumerate() {
        if i > 0 {
            out.push(':');
        }
        out.push_str(std::str::from_utf8(chunk).unwrap_or("00"));
    }
    Some(out)
}

/// Primeros 3 bytes de una MAC normalizada.
pub fn prefix_of(mac: &str) -> Option<u32> {
    let hex: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() < 6 {
        return None;
    }
    u32::from_str_radix(&hex[..6], 16).ok()
}

/// ¿La MAC es localmente administrada (normalmente aleatoria por privacidad)?
pub fn is_locally_administered(mac: &str) -> bool {
    let hex: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() < 2 {
        return false;
    }
    u8::from_str_radix(&hex[..2], 16).map(|b| b & 0x02 != 0).unwrap_or(false)
}

/// Fabricante según el prefijo OUI de la MAC.
pub fn lookup(mac: &str) -> String {
    if let Some(prefix) = prefix_of(mac) {
        if let Some((_, name)) = TABLE.iter().find(|(p, _)| *p == prefix) {
            return (*name).to_string();
        }
    }
    if is_locally_administered(mac) {
        "Desconocido (MAC aleatoria)".to_string()
    } else {
        "Desconocido".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_mac_with_dashes_and_colons() {
        assert_eq!(normalize_mac("d4-61-95-ed-e9-69").unwrap(), "D4:61:95:ED:E9:69");
        assert_eq!(normalize_mac("d4:61:95:ed:e9:69").unwrap(), "D4:61:95:ED:E9:69");
        assert!(normalize_mac("no-es-mac").is_none());
    }

    #[test]
    fn looks_up_known_vendors() {
        assert_eq!(lookup("A4:5E:60:11:22:33"), "Apple");
        assert_eq!(lookup("B8:27:EB:00:00:01"), "Raspberry Pi");
        assert_eq!(lookup("34:AF:2C:00:00:01"), "Nintendo");
        assert_eq!(lookup("84:17:15:00:00:01"), "Sony Interactive Entertainment");
    }

    #[test]
    fn unknown_and_random_macs() {
        assert_eq!(lookup("02:11:22:33:44:55"), "Desconocido (MAC aleatoria)");
        assert_eq!(lookup("00:11:22:33:44:55"), "Desconocido");
        assert!(is_locally_administered("AE:FA:B5:18:12:0A"));
        assert!(!is_locally_administered("D4:61:95:ED:E9:69"));
    }
}
