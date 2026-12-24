// Everyday spellings for the converter in latin.js, the way people type them in chats and song titles.
// Letter rules handle everything that isn't here. Format: word spelling, separated by spaces.

// An underscore in a spelling stands for a space.
function pairs(text) {
    const list = text.trim().split(/\s+/), out = [];
    for (let i = 0; i < list.length; i += 2)
        out.push([list[i], list[i + 1].replace(/_/g, ' ')]);
    return out;
}

export const HINDI = pairs(`
मैं main में mein मे mein हम hum हमको humko हमने humne हमें humein हमे hume हमसे humse हमारा hamara हमारी hamari हमारे hamare हमनें humne
तू tu तुम tum तुमको tumko तुमने tumne तुमसे tumse तुम्हें tumhein तुम्हे tumhe तुझे tujhe तुझको tujhko तुझसे tujhse तुझमें tujhmein तुझपे tujhpe तूने tune तेरा tera तेरी teri तेरे tere तुम्हारा tumhara
मुझे mujhe मुझको mujhko मुझसे mujhse मुझमें mujhmein मुझपे mujhpe मैंने maine मैने maine मेरा mera मेरी meri मेरे mere
आप aap आपको aapko आपसे aapse आपका aapka आपकी aapki आपके aapke आपने aapne
यह yeh ये ye वह woh वो woh वे ve इस is उस us इसे ise उसे use इन in उन un इसका iska इसकी iski इसके iske उसका uska उसकी uski उसके uske उसको usko इसको isko उन्हें unhein इन्हें inhein
नहीं nahi नही nahi नहि nahi ना na न na मत mat नई nayi नयी nayi नए naye नये naye
है hai हैं hain हूँ hoon हूं hoon हो ho था tha थी thi थे the थीं thi हुआ hua हुई hui हुए hue हुवा hua
क्या kya क्यों kyun क्यूँ kyun क्यूं kyun क्यू kyun कि ki की ki का ka के ke को ko से se पे pe पर par ने ne तो toh तक tak
और aur या ya भी bhi ही hi जो jo सो so अब ab तब tab जब jab कब kab फिर phir फ़िर phir अगर agar मगर magar लेकिन lekin
यहाँ yahan यहां yahan वहाँ wahan वहां wahan कहाँ kahan कहां kahan जहाँ jahan जहां jahan यहीं yahin वहीं wahin कहीं kahin नज़दीक nazdeek
कौन kaun कोई koi कुछ kuch कई kai किस kis किसी kisi किसको kisko जिस jis जिसे jise जिसका jiska कितना kitna सब sab सभी sabhi सारा saara सारी saari सारे saare
माँ maa मां maa पापा papa मामा mama बाबा baba दादा dada भाई bhai बहन behen बेहन behen दीदी didi बच्चा baccha बच्चे bacche
हाँ haan हां haan जी ji जा jaa गा gaa आ aa खा khaa ला laa दो do लो lo हे hey ऐ ae ए ae ओ o ओए oye ओये oye अरे arre वाह wah हाय haaye हाए haaye उफ uff उफ़ uff ओह oh आह aah
प्यार pyaar प्यारा pyaara प्यारी pyaari इश्क ishq इश्क़ ishq मोहब्बत mohabbat मुहब्बत mohabbat चाहत chahat चाहा chaha चाहूँ chahun चाहूं chahun चाहे chahe चाहता chahta चाहती chahti चाहिए chahiye चाहिये chahiye
दिल dil दिलों dilon दिलबर dilbar धड़कन dhadkan जान jaan जानाँ jaana जानां jaana जानम jaanam जानेमन jaaneman जाने jaane जानी jaani सनम sanam सजन sajan सजना sajna साजन saajan सजनी sajni बलम balam बालम baalam
ज़िंदगी zindagi ज़िंदा zinda ज़िन्दगी zindagi दुनिया duniya जहान jahaan ख़ुदा khuda रब rab रब्बा rabba भगवान bhagwan ईश्वर ishwar अल्लाह allah मौला maula सजदा sajda इबादत ibaadat
आज aaj कल kal रात raat रातें raatein दिन din सुबह subah शाम shaam पल pal पलों palon वक़्त waqt वक्त waqt साल saal सदा sada हमेशा hamesha कभी kabhi अभी abhi तभी tabhi ज़रा zara ज़रूर zaroor ज़रूरत zaroorat
आँख aankh आँखें aankhein आँखों aankhon आंखे aankhein नज़र nazar नज़रें nazrein नज़रों nazron नज़ारा nazara नज़ारे nazare आँसू aansu आंसु aansu होंठ honth होठ honth होंठों honthon होठों honthon
चाँद chaand चांदनी chaandni चाँदनी chaandni तारे taare तारा taara सितारे sitare सूरज suraj आसमान aasmaan आसमाँ aasma आसमां aasma ज़मीन zameen ज़मीं zameen बारिश baarish सावन sawan मौसम mausam हवा hawa हवाएँ hawaayein हवाओं hawaon पानी paani आग aag
ख़्वाब khwaab ख्वाब khwaab ख़्वाबों khwaabon सपना sapna सपने sapne यादें yaadein याद yaad यादों yaadon दर्द dard ग़म gham गम gham ज़ख़्म zakhm ज़ख्म zakhm जख्म zakhm जुदाई judaai तन्हा tanha तनहा tanha तन्हाई tanhai तनहाई tanhai
साथ saath साथी saathi साथिया saathiya दोस्त dost दोस्ती dosti यार yaar यारों yaaron यारा yaara यारी yaari दुश्मन dushman लोग log लोगों logon
बेवफ़ा bewafa वफ़ा wafa वफ़ाएँ wafayein क़सम kasam कसम kasam क़समें kasmein वादा waada वादे waade वादों waadon
दीवाना deewana दीवानी deewani दिवाना deewana दिवानी deewani दीवाने deewane दिवाने deewane दीवानगी deewangi मस्ताना mastana मस्त mast मस्ती masti नशा nasha शराब sharaab शराबी sharaabi मयकदा maikada
ख़ुशी khushi ख़ुश khush ख़ुद khud ख़ूब khoob ख़ूबसूरत khoobsurat खूबसूरत khoobsurat हसीन haseen हसीना haseena हुस्न husn अदा ada अदाएँ adaayein जवानी jawani जवां jawaan जवाँ jawaan जवान jawaan
आवाज़ awaaz ख़ामोश khamosh ख़ामोशी khamoshi ख़ामोशियाँ khamoshiyan ख़ामोशियां khamoshiyan इंतज़ार intezaar इंतिज़ार intezaar इंतेज़ार intezaar बेकरार bekaraar बेक़रार beqaraar क़रार qaraar इक़रार iqraar इनकार inkaar इज़हार izhaar एहसास ehsaas अहसास ehsaas एतबार aitbaar ऐतबार aitbaar
क़िस्मत kismat किस्मत kismat तक़दीर taqdeer मंज़िल manzil मंज़िलें manzilein रास्ता raasta रास्ते raaste राह raah राहें raahein राहों raahon सफ़र safar हमसफ़र humsafar हमदम humdum हमनवा humnava मुसाफ़िर musafir ठिकाना thikana
सिर्फ़ sirf तरफ़ taraf फ़िकर fikar फ़िक्र fikr फ़ना fanaa फ़िदा fida फ़साना fasana अफ़साना afsana महफ़िल mehfil शिकायत shikayat मुलाक़ात mulaqaat मुलाकात mulaqaat मुलाकातें mulaqatein मुलाक़ातें mulaqatein दर्दनाक dardnaak बात baat बातें baatein बातों baaton
शहर sheher ज़हर zeher महल mahal महक mehek महका mehka लहर leher ठहर theher पहर peher दोपहर dopahar गहरा gehra बहुत bahut बहोत bahut जगह jagah वजह wajah तरह tarah कहना kehna कहा kaha कहो kaho कहूँ kahun कहूं kahun कहता kehta कहती kehti कहते kehte रहना rehna रहा raha रहूँ rahun रहूं rahun पहला pehla पहली pehli पहले pehle
अच्छा achha अच्छी achhi अच्छे achhe सच sach सच्चा saccha सच्ची sacchi झूठ jhooth झूठा jhootha बुरा bura बड़ा bada बड़ी badi छोटा chhota छोटी chhoti थोड़ा thoda थोड़ी thodi ज़्यादा zyada ज्यादा zyada
एक ek दो do तीन teen चार chaar पाँच paanch पांच paanch सौ sau हज़ार hazaar हज़ारों hazaaron लाख laakh लाखों laakhon दोनों dono दोनो dono दूसरा doosra
आजा aaja आओ aao आया aaya आई aayi आयी aayi आए aaye आये aaye आएगा aayega आएगी aayegi आऊँ aaun आऊं aaun जाऊँ jaaun जाऊं jaaun जाओ jaao जाए jaaye जाये jaaye जाएगा jaayega जाएगी jaayegi जाना jaana जाता jaata गया gaya गयी gayi गई gayi गए gaye गये gaye लाया laaya लाई laayi पाया paaya पाई paayi छाया chhaya छाई chhayi छाए chhaye
करूँ karun करूं karun करें karein करे kare करना karna कर kar किया kiya किये kiye किए kiye दिया diya दिये diye दिए diye लिया liya लिये liye लिए liye पिया piya जिया jiya हिया hiya देखा dekha देखो dekho देख dekh देखूँ dekhun देखूं dekhun सुनो suno सुन sun सुना suna बोल bol बोलो bolo चल chal चलो chalo चला chala रुक ruk रुको ruko मिल mil मिला mila मिले mile मिलन milan
बिन bin बिना bina संग sang रंग rang रंगीला rangeela गाना gaana गीत geet संगीत sangeet धुन dhun सुर sur राग raag नाच naach झूम jhoom नैना naina नैन nain नैनों nainon बदन badan बाँहों baahon बाहों baahon बाँहें baahein बाहें baahein ज़ुल्फ़ zulf ज़ुल्फ़ें zulfein ज़ुल्फ़ों zulfon गाल gaal कमर kamar चेहरा chehra मुँह munh मुंह munh हाथ haath हाथों haathon पाँव paaon पांव paaon
कैसा kaisa कैसे kaise कैसी kaisi ऐसा aisa ऐसे aise ऐसी aisi जैसा jaisa जैसे jaise वैसे vaise पैसा paisa पैसे paise
वाला wala वाली wali वाले wale वालों walon वतन watan वापस wapas वरना warna वहम veham सवाल sawaal जवाब jawaab सुकून sukoon जुनून junoon जादू jaadu रूबरू rubaru मुश्किल mushkil आसान aasaan कोशिश koshish मतलब matlab मजबूर majboor मज़बूर majboor गुज़ारिश guzaarish गुज़रे guzre आशिक़ aashiq आशिक aashiq आशिक़ी aashiqui आशिकी aashiqui मेहरबान meherbaan मेहरबानी meherbani शुक्रिया shukriya कृष्ण krishna कृष्णा krishna राम ram सीता sita राधा radha श्याम shyam शिव shiv शंभू shambhu ॐ om सिंह singh स्वामी swami
तारीफ़ tareef तकलीफ़ takleef ख़बर khabar बेख़बर bekhabar बेताब betaab बेताबी betaabi बेचैन bechain बेचैनी bechaini बेहतर behtar बेहद behad बेहोश behosh बेशक beshak बेगम begum बेशरम besharam हौले haule धीरे dheere ज़ोर zor ज़िद zid ज़िक्र zikr ज़माना zamana ज़माने zamane नज़्म nazm साज़ saaz नाज़ naaz अंदाज़ andaaz आज़ाद aazaad आज़ादी aazaadi आज़मा aazma रोज़ roz चीज़ cheez तेज़ tez इजाज़त ijaazat इज्ज़त izzat इज़्ज़त izzat लफ़्ज़ lafz लफ्ज lafz लफ्ज़ों lafzon
हंसना hansna हँसना hansna हंसी hansi हँसी hansi हंसते hanste हँसते hanste संभल sambhal संभालो sambhalo कायनात kaaynaat दरमियाँ darmiyaan दरमियां darmiyaan अनजाना anjaana अंजाना anjaana अंजान anjaan परदेसी pardesi परदेस pardes परदा parda पर्दा parda बंजारा banjara
`);

export const PUNJABI = pairs(`
ਮੈਂ main ਮੈ main ਤੂੰ tu ਤੂ tu ਮੈਨੂੰ mainu ਮੈਨੂ mainu ਤੈਨੂੰ tenu ਤੈਨੂ tenu ਸਾਨੂੰ saanu ਤੁਹਾਨੂੰ tuhanu ਉਹਨੂੰ ohnu ਇਹਨੂੰ ehnu ਓਹਨੂੰ ohnu ਨੂੰ nu ਨੂ nu ਤੁਸੀਂ tusi ਤੁਸੀ tusi ਅਸੀਂ asi ਅਸੀ asi ਉਹ oh ਓਹ oh ਇਹ eh ਏਹ eh ਏ ae ਐ ae ਵੇ ve ਨੀ ni
ਮੇਰਾ mera ਮੇਰੀ meri ਮੇਰੇ mere ਤੇਰਾ tera ਤੇਰੀ teri ਤੇਰੇ tere ਸਾਡਾ saada ਸਾਡੀ saadi ਸਾਡੇ saade ਤੁਹਾਡਾ tuhada ਤੁਹਾਡੀ tuhadi ਤੈਥੋਂ taithon ਮੈਥੋਂ maithon ਮੇਰੇਆ mereya ਤੇਰਿਆਂ teriyan
ਨਹੀਂ nahi ਨਹੀ nahi ਨਈਂ nai ਨਈ nai ਨਾ na ਨ na ਹਾਂ haan ਕਿਉਂ kyun ਕਿਓਂ kyun ਕਿਉ kyun ਕਿਵੇਂ kiven ਕੀ ki ਕਿ ki ਕਿਆ kya ਕਿੱਥੇ kithe ਕਿਥੇ kithe ਕਿੱਥੋਂ kithon ਇੱਥੇ ithe ਇਥੇ ithe ਉੱਥੇ uthe ਜਿੱਥੇ jithe ਕਦੇ kade ਕਦੀ kadi ਕਦੋਂ kadon ਜਦੋਂ jadon ਜਦ jad ਹੁਣ hun ਫੇਰ fer ਫਿਰ phir ਤਾਂ taan ਤੋਂ ton ਵਿੱਚ vich ਵਿਚ vich ਵਿੱਚੋਂ vichon ਨਾਲ naal ਉੱਤੇ utte ਤੇ te ਅਤੇ ate ਜਾਂ jaan ਵੀ vi ਹੀ hi ਕੋਈ koi ਕੁਝ kujh ਕੁੱਝ kujh ਕਿਸੇ kise ਸਭ sab ਸਾਰਾ saara ਸਾਰੇ saare ਸਾਰੀ saari
ਹੈ hai ਹਾਂ haan ਸੀ si ਹਨ han ਨੇ ne ਹੋ ho ਹੋਇਆ hoya ਹੋਈ hoi ਹੋਏ hoye ਹੋਵੇ hove ਸਨ san ਗਿਆ gaya ਗਈ gayi ਗਏ gaye ਪਿਆ pya ਲਿਆ leya ਕਿਹਾ keha ਰਿਹਾ reha ਰਹੀ rahi ਰਹੇ rahe ਦਿੱਤਾ ditta ਦਿੱਤੀ ditti ਕੀਤਾ keeta ਕੀਤੀ keeti ਆਜਾ aaja ਆ aa ਜਾ jaa ਲੈ lai ਦੇ de ਲਾ laa ਪਾ paa
ਪਿਆਰ pyaar ਪਿਆਰਾ pyaara ਪਿਆਰੀ pyaari ਪਿਆਰੇ pyaare ਇਸ਼ਕ ishq ਇਸ਼ਕੇ ishqe ਮੁਹੱਬਤ mohabbat ਮੋਹੱਬਤ mohabbat ਯਾਰ yaar ਯਾਰਾ yaara ਯਾਰੀ yaari ਯਾਰਾਂ yaaran ਦਿਲ dil ਦਿਲਾਂ dilan ਜਾਨ jaan ਜਿੰਦ jind ਜਿੰਦਗੀ zindagi ਜ਼ਿੰਦਗੀ zindagi ਦੁਨੀਆ duniya ਦੁਨੀਆਂ duniya ਰੱਬ rabb ਰੱਬਾ rabba ਮਾਹੀ maahi ਮਾਹੀਆ mahiya ਸੋਹਣਾ sohna ਸੋਹਣੀ sohni ਸੋਹਣੇ sohne ਸੋਹਣਿਆ sohneya ਸੱਜਣ sajjan ਸੱਜਣਾ sajjna ਸਜਣਾ sajna ਹੀਰੀਏ heeriye ਹੀਰ heer ਰਾਂਝਾ ranjha
ਕੁੜੀ kudi ਕੁੜੀਆਂ kudiyan ਕੁੜੀਏ kudiye ਮੁੰਡਾ munda ਮੁੰਡੇ munde ਜੱਟ jatt ਜੱਟੀ jatti ਜੱਟਾ jatta ਗੱਭਰੂ gabru ਗਭਰੂ gabru ਸਰਦਾਰ sardaar ਪੰਜਾਬ punjab ਪੰਜਾਬੀ punjabi ਸਿੰਘ singh ਕੌਰ kaur ਮਾਂ maa ਪਿੰਡ pind ਗੱਡੀ gaddi ਗੱਲ gall ਗੱਲਾਂ gallan ਗੱਲਾ gallan
ਅੱਖ akh ਅੱਖਾਂ akhan ਅੱਖੀਆਂ akhiyan ਅੱਖੀਆ akhiyan ਅਖੀਆਂ akhiyan ਰਾਤ raat ਰਾਤਾਂ raatan ਨਾਂ naa ਨਾਮ naam ਆਉਂਦਾ aunda ਆਉਂਦੀ aundi ਆਉਂਦੇ aunde ਜਾਂਦਾ jaanda ਜਾਂਦੀ jaandi ਦਿਨ din ਅੱਜ ajj ਕੱਲ੍ਹ kal ਕੱਲ kal ਚੰਨ chann ਚੰਨਾ channa ਚੰਗਾ changa ਚੰਗੀ changi ਬੜਾ bada ਬਹੁਤ bahut ਬੋਹਤ bahut ਬਾਹਲਾ bahla ਇੱਕ ik ਇਕ ik ਦੋ do ਲੱਖ lakh ਵਾਰ vaar ਵਾਰੀ vaari ਵਾਲਾ wala ਵਾਲੀ wali ਵਾਲੇ wale ਵਾਂਗ vaang ਵਾਂਗੂੰ vaangu
ਲੱਗਦਾ lagda ਲਗਦਾ lagda ਲੱਗਦੀ lagdi ਲਗਦੀ lagdi ਲੱਗੀ laggi ਲੱਗੇ lagge ਵੇਖ vekh ਵੇਖਾਂ vekhan ਦੇਖ dekh ਨੱਚ nach ਨੱਚਣ nachan ਨੱਚਦੀ nachdi ਸੋਚ soch ਯਾਦ yaad ਯਾਦਾਂ yaadan ਖ਼ਵਾਬ khwaab ਖਵਾਬ khwaab ਸੁਪਨਾ supna ਸੁਪਨੇ supne ਸ਼ਹਿਰ shehar ਮਹਿਕ mehak ਵਹਿਮ veham ਸ਼ਰਾਬ sharaab ਦਾਰੂ daaru ਨਸ਼ਾ nasha ਨਖਰਾ nakhra ਨਖ਼ਰਾ nakhra ਨਖਰੇ nakhre ਅੱਗ agg ਪਾਣੀ paani ਹਵਾ hawa ਹਵਾਵਾਂ hawawan ਜਵਾਨੀ jawani ਕਿਸਮਤ kismat ਵਿਆਹ viah ਲੈਕੇ laike ਜਿਹੜਾ jehda ਜਿਹੜੀ jehdi ਜਿਹੜੇ jehde ਓਏ oye ਓਇ oye ਬੱਲੇ balle ਹਾਏ haaye ਹਾਇ haaye ਵਾਹ wah ਸਹੁੰ saunh ਵਾਹਿਗੁਰੂ waheguru ੴ ik_onkar ਕੱਲੀ kalli ਕੱਲਾ kalla ਰੁੱਸ russ ਧੁੱਪ dhupp ਛੱਡ chhadd ਛੱਡਕੇ chhadke ਫੁੱਲ phull
`);

// Urdu words the lists above don't share, or that Urdu spells like another word.
export const URDU = pairs(`
گا ga تُو tu پرانی purani پرانا purana پرانے purane سڑک sadak سڑکیں sadkein روشنی roshni جیوں jiyun لگی lagi لگے lage لگا laga لگائی lagaayi سمجھ samajh
نہ na کہ ke پہ pe چہ cheh وہی wahi یہی yehi اس us آس aas ان un اسی usi اِس is اُس us اِسی isi اُسی usi اِن in اُن un اُنہیں unhein انہیں unhein اپنے apne اپنی apni اپنا apna اپ aap
مجھ mujh تجھ tujh مرا mera مری meri مِری meri مرے mere ترا tera تری teri ترے tere تمھیں tumhein تمہیں tumhein تمھی tumhi تمہی tumhi تمہارا tumhara تمہاری tumhari تمہارے tumhare تمھارا tumhara تمھاری tumhari تمھارے tumhare ہمرا humra ہمری humri توری tori
مورا mora موری mori کدھر kidhar ادھر idhar اُدھر udhar جدھر jidhar یوں yun جوں joon کیونکہ kyunki چونکہ chunke بلکہ balke ورنہ warna گر gar گرچہ garche مگر magar لیکن lekin تاکہ taake کتنا kitna کتنے kitne کتنی kitni جتنا jitna جتنے jitne
جتنی jitni اتنا itna اتنے itne اتنی itni ہمہ hama ہمیشہ hamesha بے be لیے liye چلیں chalein جائیں jaayein ہوئی hui ہوئے hue ہوا hua ہوں hoon ہونا hona ہونے hone ہونی honi دو do دے de لے le گے ge دی di
ممکن mumkin ناممکن namumkin مشکل mushkil جسم jism رسم rasm نفس nafs وصل wasl ہجر hijr صبر sabr قبر qabr ابر abr شکر shukr ذکر zikr فکر fikr حشر hashr حکم hukm ظلم zulm علم ilm عمر umar عمریں umrein شمع shama شرم sharm
گرم garm نرم narm زخم zakhm درد dard سرد sard مرد mard فرد fard گرد gard برق barq فرق farq غرق gharq سرخ surkh سخت sakht وقت waqt تخت takht بخت bakht دست dast مست mast ہست hast شب shab لب lab رب rabb
جنت jannat قسمت qismat قسم qasam کسم qasam حسرت hasrat حسرتیں hasratein نفرت nafrat فرصت fursat فرقت furqat قربت qurbat غربت ghurbat شہرت shohrat عزت izzat ذلت zillat شدت shiddat مدت muddat منت minnat محنت mehnat رحمت rehmat زحمت zehmat برکت barkat حرکت harkat
ہمت himmat قیمت qeemat قیامت qayamat ملامت malamat سلامت salamat عبادت ibaadat عادت aadat شکایت shikayat عنایت inaayat روایت riwayat نہایت nihayat حقیقت haqeeqat طبیعت tabiyat مصیبت museebat ضرورت zaroorat صورت surat مورت moorat عورت aurat دولت daulat جرأت jurrat جرات jurrat رنج ranj
رنجش ranjish رنجشیں ranjishein بارش baarish بارشیں baarishein خواہش khwahish خواہشیں khwahishein خواہشات khwahishaat سازش saazish گزارش guzaarish گردش gardish دلکش dilkash مہوش mehwash ہوش hosh جوش josh خاموش khamosh خاموشی khamoshi خاموشیاں khamoshiyan مدہوش madhosh بیہوش behosh آغوش aaghosh خوش khush خوشی khushi
خوشیاں khushiyan خوشیوں khushiyon خوشبو khushboo خود khud خودی khudi بیخودی bekhudi خوف khauf شوق shauq ذوق zauq موت maut موج mauj فوج fauj قوم qaum نوبت naubat دور door دوری doori دوریاں dooriyan حور hoor نور noor سرور suroor سُرور suroor قصور qasoor
ضرور zaroor ضروری zaroori مجبور majboor مجبوری majboori مجبوریاں majbooriyan دستور dastoor دستوری dastoori مشہور mashhoor منظور manzoor حضور huzoor غرور ghuroor مغرور maghroor شعور shaoor ادھورا adhoora ادھوری adhoori ادھورے adhoore پورا poora پوری poori پورے poore چور chor چوری chori شور shor
زور zor زوری zori اور aur طور taur دھوپ dhoop روپ roop خون khoon سکون sukoon جنون junoon قانون qaanoon پھول phool پھولوں phoolon بھول bhool دھول dhool جھولا jhoola روح rooh روحوں roohon جھوٹ jhooth جھوٹا jhootha جھوٹی jhoothi جھوٹے jhoothe ٹوٹ toot
ٹوٹا toota ٹوٹے toote ٹوٹی tooti چھو chhoo چھوا chhua رو ro ڈوب doob ڈوبے doobe ڈوبا dooba بوند boond بوندیں boondein جگنو jugnu آنسو aansu بازو baazu پہلو pehlu گفتگو guftagu جستجو justuju آرزو aarzoo آرزوئیں aarzuein ہوبہو hubahu چار chaar سو sau
مزدور mazdoor طوفان toofan طوفاں toofaan کون kaun موسم mausam غور ghaur شعلہ shola شعلے shole گل gul گلاب gulaab گلابی gulaabi گلشن gulshan گلزار gulzaar گلستاں gulistaan گلاں gallan گلی gali گلیاں galiyan گلیوں galiyon دلہن dulhan دولہا dulha دلدار dildaar دلبر dilbar
دلربا dilruba دلنشیں dilnasheen دلنشین dilnasheen ہمنشیں hamnasheen ہمسفر humsafar ہمدم humdum ہمراز humraaz ہمنوا humnawa ہمدرد humdard دلوں dilon دلاں dilan دلداراں dildaaran صنم sanam صندلیں sandaleen مرمریں marmareen جبیں jabeen حسیں haseen حسین haseen نازنیں naazneen زمیں zameen زمین zameen یقیں yaqeen
یقین yaqeen آفریں aafreen آفرین aafreen حزیں hazeen مشین machine گماں gumaan گمان gumaan گم gum گمشدہ gumshuda نشاں nishaan نشان nishaan نشہ nasha نشے nashe نشانی nishaani جہان jahaan جہاں jahaan سماں samaan سماء sama سما sama آسماں aasmaan داستاں daastaan داستان daastaan
داماں daamaan مہرباں meherbaan مہربان meherbaan ارماں armaan ارمان armaan ارمانوں armaanon ویراں veeraan ویران veeraan حیراں hairaan حیران hairaan پریشاں pareshaan پریشان pareshaan انساں insaan انسان insaan احساں ehsaan احسان ehsaan آساں aasaan جاناں jaanaan کہاں kahaan ہستی hasti بستی basti مستی masti
نگاہ nigaah نگاہیں nigaahein نگاہوں nigaahon نگہ nigah گناہ gunaah پناہ panaah تباہ tabaah گواہ gawaah راہ raah راہیں raahein راہوں raahon ماہ maah بارگاہ baargaah درگاہ dargaah چاہ chaah چاہیے chahiye چاہئے chahiye چاہتیں chahatein واہ waah آہ aah جگہ jagah تہہ teh
کہہ keh رہ reh سہہ seh وعدہ waada وعدے waade وفا wafa وفائیں wafaein بیوفا bewafa بیوفائی bewafai جفا jafa جفائیں jafaein ادائیں adaein صدا sada صدائیں sadaein سدا sada خدا khuda خدایا khudaya جدا juda خفا khafa فدا fida ہوائیں hawaein دعا dua
دعائیں duaein دوا dawa دوائیں dawaein سزا saza سزائیں sazaein قضا qaza فضا fiza فضائیں fizaein فضاؤں fizaon گھٹا ghata گھٹائیں ghataein ردا rida بلا bala بلائیں balaein حیا haya رضا raza رضائے raza-e مزہ maza مزے maze سزائے saza-e نغمہ naghma نغمے naghme
قصہ qissa قصے qisse حصہ hissa غصہ gussa وقفہ waqfa لمحہ lamha لمحے lamhe لمحوں lamhon لمحات lamhaat چہرہ chehra چہرے chehre چہروں chehron پردہ parda سجدہ sajda سجدے sajde سجدوں sajdon رستہ rasta رستے raste راستہ raasta راستے raaste راستوں raaston رشتہ rishta
رشتے rishte فرشتہ farishta کنارہ kinara کنارے kinare ستارہ sitara ستارے sitare ستاروں sitaron اشارہ ishara اشارے ishare نظارہ nazara نظارے nazare نظاروں nazaron دوبارہ dobara سہارا sahara سہارے sahare ہمارے hamare شمارا shumara پیارے pyaare پیارا pyaara پیاری pyaari پیاس pyaas پیاسا pyaasa
پیاسی pyaasi دھیان dhyaan خیال khayal خیالوں khayalon خیالات khayalaat سوال sawaal سوالی sawaali جواب jawaab دھڑکن dhadkan دھڑکنیں dhadkanein دھڑکتا dhadakta دھڑک dhadak زندگی zindagi زندگانی zindagani بندگی bandagi زندہ zinda عاشقی aashiqui عاشق aashiq معشوق mashooq دیوانہ deewana دیوانے deewane دیوانگی deewangi
دیوانوں deewanon مستانہ mastana پروانہ parwana افسانہ afsana فسانہ fasana زمانہ zamana بہانہ bahana ٹھکانہ thikana نشانہ nishana خزانہ khazana ویرانہ veerana میخانہ maikhana مے mai پیمانہ paimana انتظار intezaar انتہا inteha ابتدا ibtida اعتبار aitbaar اختیار ikhtiyaar اظہار izhaar انکار inkaar اقرار iqraar
قرار qaraar بیقرار beqaraar شکار shikaar خمار khumaar بیمار beemaar بہار bahaar بہاریں bahaarein بہاروں bahaaron پکار pukaar پکارا pukaara پکارے pukaare پکاروں pukaarun نکھار nikhaar سنگھار singhaar اتار utaar اتارا utaara گزار guzaar گزارا guzaara گزرے guzre گزر guzar گزرا guzra امتحاں imtehaan
امتحان imtehaan احساس ehsaas اداس udaas اداسی udaasi لباس libaas التجا iltija تمنا tamanna تمنائیں tamannaein دنیا duniya صبح subah شام shaam سحر seher سفر safar نظر nazar اثر asar خبر khabar بشر bashar قدر qadr صدر sadr شہر sheher شہروں shehron لہر leher
لہریں lehrein زہر zeher قہر qeher پہر pehar مہر meher مہک mehek مہکتی mehekti مہکے meheke بہک behek بہکے beheke بہکی beheki بہت bohat بہتر behtar محفل mehfil محفلوں mehfilon محل mahal محبوب mehboob محبوبہ mehbooba محرم mehram محروم mehroom محتاج mohtaaj محبتیں mohabbatein
منزل manzil منزلیں manzilein منظر manzar مسافر musafir مسلسل musalsal مبتلا mubtala مبارک mubarak مقدر muqaddar مقدس muqaddas مکمل mukammal مختلف mukhtalif معلوم maloom مراسم maraasim موسیقی mausiqi مجنوں majnu لیلیٰ laila لیلوی lailvi الف alif ہیر heer رانجھا ranjha گنگناتا gungunata مسکرا muskura
مسکراتا muskurata مسکراتے muskurate مسکراہٹ muskurahat مسکان muskaan سنا suna سنائے sunaye سناؤں sunaun سنائی sunaai سننا sunna بلائے bulaye بھلا bhula بھلایا bhulaya بھلانا bhulana چھپا chhupa چھپ chhup چھپانا chhupana چھپائے chhupaye نبھا nibha نبھانا nibhana نبھانے nibhane دکھا dikha دکھانے dikhane
دکھانا dikhana دکھائے dikhaye دکھلایا dikhlaya دکھ dukh دکھوں dukhon سکھ sukh سکھی sakhi لکھ likh لکھا likha لکھی likhi لکھے likhe لکھوں likhun لکھنا likhna لکھاں likhan مل mil ملا mila ملے mile ملی mili ملنا milna ملتے milte ملتا milta ملتی milti
ملیں milein ملوں milun ملن milan ملاقات mulaqat ملاقاتیں mulaqatein ملائی milaai ملایا milaya کھل khil کھلتا khilta کھلا khula کھلے khule کھلی khuli کھلونا khilona کلی kali کلیاں kaliyan نکل nikal نکلا nikla نکلے nikle نکلی nikli گرا gira گرے gire گرتے girte
بکھر bikhar بکھرا bikhra بکھرے bikhre بکھری bikhri بچھڑ bichhad بچھڑے bichhde بچھڑا bichhda سنور sanwar سنوارا sanwara سنوارے sanware اٹھ uth اٹھا utha اٹھے uthe اٹھائے uthaye اڑ ud اڑنا udna اڑا uda اڑے ude الجھ ulajh الجھے uljhe الجھن uljhan الجھی uljhi
سلجھ sulajh رک ruk رکا ruka رکے ruke رکی ruki جھک jhuk جھکا jhuka جھکائی jhukai جھکی jhuki چن chun چنا chuna چرا chura چرایا churaya دیکھے dekhe دیکھنے dekhne دیکھنا dekhna بتاؤ batao بتاؤں bataun بتا bata بتائے bataye بتائیں batayein بنائیں banayein
سجائیں sajaein اتاریں utaarein نبھائیں nibhayein کھنچا khincha دھڑکنوں dhadkanon ٹھہر thehar ٹھہرا thehra ہنس hans ہنسی hansi ہنستے hanste رتیاں ratiyan بتیاں batiyan پریت preet گیت geet گیتوں geeton سنگ sang رنگ rang رنگوں rangon کرن kiran کرنیں kirnein برس baras برسات barsaat
برسے barse ترس taras ترسے tarse ترشا tarsha ادا ada امید umeed امیدیں umeedein امیدوں umeedon ارادے iraade ارادہ iraada اِرادے iraade ارادوں iraadon اجازت ijaazat اداسیاں udaasiyan انگ ang انگلی ungli انگلیاں ungliyan شرما sharma سلسلہ silsila سلسلے silsile سبب sabab سراب saraab
شراب sharaab شراباں sharaaban کتاب kitaab کتابیں kitaabein کتابوں kitaabon حساب hisaab نقاب naqaab شباب shabaab حجاب hijaab حجابانہ hijaabana مہتاب mehtaab آفتاب aaftaab چاند chaand چاندنی chaandni مستقبل mustaqbil شاعر shaayar شاعری shaayari عجب ajab غضب ghazab عجیب ajeeb قریب qareeb غریب ghareeb
رقیب raqeeb نصیب naseeb نصیبوں naseebon حبیب habeeb طبیب tabeeb عیسیٰ isa موسیٰ musa مصطفیٰ mustafa مجتبیٰ mujtaba محمد muhammad اللہ allah الله allah اللّہ allah مولا maula مولیٰ maula علی ali نبی nabi رسول rasool خواجہ khwaja پیر peer مرشد murshid داتا daata
قلندر qalandar صوفی sufi کعبہ kaaba مدینہ madina مدینے madine مکہ makkah آقا aaqa کرم karam حرم haram حرام haraam حلال halaal عرب arab عجم ajam لقب laqab کوثر kausar نماز namaaz اذان azaan قرآن quran مسجد masjid مندر mandir تاجدار taajdaar کاتب kaatib
مشک mushk قاصد qaasid مونس moonis فرخندہ farkhunda رشک rashk اوقات auqaat اوراق auraaq جذبات jazbaat جذبہ jazba ملاقاتوں mulaqaton وفاداری wafadari بدگمانی badgumaani بیچارہ bechara تعبیر taabeer تصور tasavvur تجلی tajalli عنبر ambar فشاں fishaan ذمہ zimma عاجز aajiz ظاہر zaahir باطن baatin
اسما asma ثاقی saaqi ساقی saaqi چوکھٹ chaukhat کاجل kaajal بادل baadal ساحل saahil قاتل qaatil کامل kaamil شامل shaamil حاصل haasil لازم laazim عالم aalam ظالم zaalim ناداں naadaan نادان naadaan سدھ sudh بدھ budh بیری bairi ویری vairi سجن sajan سجنا sajna
ساجن saajan بالم baalam رہیں rahein رہیگی rahegi کریگا karega ہوگا hoga ہوگی hogi ہوگے hoge ہونگے honge جائیگا jaayega نوں nu توں tu تُوں tu وی vi دا da دیاں diyan ایہہ eh ایہ eh ایہو eho اوہ oh اوہی ohi اوہدا ohda
اوہدی ohdi اوہدے ohde اوہنوں ohnu ایہنوں ehnu اک ik اِک ik کجھ kujh کوئ koi ہُن hun کِیہ ki کیہ ki کیہہ ki کیویں kiven کِویں kiven ایویں aiven جیوں jivein جویں jiven کساں kisaan کینوں kinnu کول kol کولوں kolon ہووے hove
جاوے jaave آوے aave لاوے laave چاہوے chaahve ہوندا honda ہوندی hondi ہوندے honde جاندا jaanda جاندی jaandi جاندے jaande چاہندا chahunda چاہندے chahunde منگدی mangdi منگدا mangda ہسدی hasdi ہسدے hasde گئیاں gaiyan ائیاں aaiyan آئیاں aaiyan جدائیاں judaiyan سجناں sajna ڈھولا dhola
ڈھولنا dholna ماہی maahi ماہیا maahiya سوہنا sohna سوہنی sohni سوہنے sohne سوہنیا sohniya کڑی kudi کُڑی kudi کڑیے kudiye منڈا munda مُنڈا munda اکھ akh اکھاں akhan اکھیاں akhiyan اکھیوں akhiyon ہتھ hath نچ nach نچدی nachdi دھپ dhup دھپاں dhupan چھاں chhaan
پچھے pichhe پچھ puchh پُچھاں puchhan اگے agge تھلے thalle اُتے utte رُس rus دتے ditte لتی litti چھڈ chhad چھڈو chhaddo چھڈیا chhadeya جِنّے jinne دسیا dasseya دسّیا dasseya تکیا takkeya تکّیا takkeya چڑھیا chadheya سمجھاواں samjhaavan لکاواں lukaavan بلاواں bulaavan وکھاواں vikhaavan
سجاواں sajaavan راہواں raahvan بانہواں baahvan چاہواں chaahvan پاہواں paahvan لاہواں laahvan شرماناں sharmaana بتھیرا bathera گھیو ghyo نہیوں naiyo نئیں nai لئیے laiye گما guma بھسوڑی bhasoodi آں aan اں aan ایں ain ایاں aiyan یاں yaan ا a ب ba چ ch
ی i ے e و o ہ h
`);

// English words written in Hindi or Punjabi letters. Compared loosely, so one entry covers both scripts.
export const ENGLISH = pairs(`
लव love यू you यु you आय I माय my मी me वी we शी she इट it इट्स it's इज़ is आर are एम am द the एंड and ऐंड and ऑफ of ऑन on नो no येस yes यस yes यो yo याह yeah या़ह yeah
बेबी baby बेब babe हनी honey डार्लिंग darling स्वीट sweet स्वीटहार्ट sweetheart हार्ट heart सोल soul माइंड mind बॉडी body ब्यूटी beauty ब्यूटीफुल beautiful क्यूट cute सेक्सी sexy हॉट hot कूल cool स्मार्ट smart हैंडसम handsome
गर्ल girl गर्ल्स girls बॉय boy बॉयज़ boys मैन man लेडी lady लेडीज़ ladies किंग king क्वीन queen प्रिंस prince प्रिंसेस princess एंजल angel एंजेल angel बॉस boss हीरो hero हीरोइन heroine स्टार star सुपरस्टार superstar सुपर super
फ्रेंड friend फ्रेंड्स friends गर्लफ्रेंड girlfriend बॉयफ्रेंड boyfriend ब्रेकअप breakup मैरिज marriage डेट date मिस miss मिसिंग missing मिस्टर mister मैडम madam
पार्टी party डांस dance डांसर dancer डीजे DJ म्यूज़िक music सॉन्ग song सॉंग song बीट beat बीट्स beats क्लब club फ्लोर floor रॉक rock रॉकस्टार rockstar पॉप pop रैप rap रैपर rapper रीमिक्स remix हिप hip हॉप hop जैज़ jazz गिटार guitar स्पीकर speaker वॉल्यूम volume
व्हिस्की whisky विस्की whisky वोडका vodka बीयर beer रम rum वाइन wine बॉटल bottle पैग peg पेग peg शॉट shot शॉट्स shots कॉफी coffee चॉकलेट chocolate पिज़्ज़ा pizza
टाइम time नाइट night नाईट night गुडनाइट goodnight डे day टुडे today टुनाइट tonight मॉर्निंग morning संडे Sunday मंडे Monday फ्राइडे Friday सैटरडे Saturday वीकेंड weekend बर्थडे birthday हैप्पी happy न्यू new ईयर year इयर year समर summer विंटर winter
लाइफ life लाईफ life ड्रीम dream ड्रीम्स dreams स्माइल smile फील feel फीलिंग feeling फीलिंग्स feelings टच touch हग hug मूड mood रोमांस romance रोमांटिक romantic फैशन fashion स्टाइल style स्वैग swag क्रेज़ी crazy मैड mad लकी lucky लोनली lonely सिंगल single डबल double सॉरी sorry प्लीज़ please थैंक्यू thank_you थैंक्स thanks हैलो hello हेलो hello बाय bye ओके okay ओक़े okay
फोन phone कॉल call मोबाइल mobile नंबर number मैसेज message चैट chat फोटो photo सेल्फी selfie कैमरा camera वीडियो video टीवी TV रेडियो radio मूवी movie फिल्म film इंटरनेट internet ऑनलाइन online फेसबुक Facebook इंस्टाग्राम Instagram व्हाट्सएप WhatsApp यूट्यूब YouTube गूगल Google
कार car बाइक bike जीप jeep ट्रक truck टैक्सी taxi ट्रेन train ड्राइव drive ड्राइवर driver रोड road स्टेशन station होटल hotel टिकट ticket स्कूल school कॉलेज college ऑफिस office सिटी city लंदन London मुंबई Mumbai बॉम्बे Bombay बंबई Bombay दिल्ली Dilli इंडिया India अमेरिका America कनाडा Canada
जीन्स jeans शर्ट shirt टीशर्ट T-shirt लिपस्टिक lipstick मेकअप makeup परफ्यूम perfume गॉगल goggle ब्रांड brand ब्रांडेड branded गुच्ची Gucci रिंग ring डायमंड diamond गोल्ड gold गोल्डन golden सिल्वर silver मनी money कैश cash बैंक bank बिज़नेस business
रेड red ब्लू blue ब्लैक black व्हाइट white पिंक pink ग्रीन green कलर colour लाइट light लाइट्स lights फायर fire फ्री free फुल full स्लो slow मोशन motion स्पीड speed नॉनस्टॉप nonstop स्टॉप stop स्टार्ट start गेम game प्लेयर player टीम team विनर winner चैंपियन champion फाइट fight गैंग gang गैंगस्टर gangster पुलिस police डॉक्टर doctor हॉस्पिटल hospital
टेंशन tension प्रॉब्लम problem चांस chance प्लान plan प्लैन plan पावर power एनर्जी energy फ्यूचर future पास्ट past बेस्ट best फर्स्ट first लास्ट last गुड good बैड bad ग्रेट great रियल real फेक fake परफेक्ट perfect स्पेशल special ओनली only फॉरएवर forever टूगेदर together ऑलवेज़ always नेवर never एवर ever बैक back लेट्स let's गो go गेट get रेडी ready वेट wait लुक look शेक shake मूव move जंप jump व्हाट what व्हाई why व्हेन when थ्री three फोर four फाइव five
`);

// Hindi words that are also English ones. They're only read as English right before these words.
export const BEFORE_ENGLISH = {
    'आई': [['I', /^(love|am|miss|like|want|wanna|need|feel|think|got|just|never|will)$/i]],
    'माई': [['my', /./]],
    'वन': [['one', /^(two|three|more|time|love|night|day)$/i]],
    'टू': [['two', /^(three|four|five)$/i], ['to', /^(you|me|the|my|go|get|love|be)$/i]],
};
