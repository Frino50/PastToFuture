package Game.Interface
{
   import Game.System.StatDef.*;
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   import flash.text.TextField;
   
   public class WorldMapFormation extends MovieClip
   {
      
      public var btn_close:SimpleButton;
      
      public var btn_remove:SimpleButton;
      
      public var equip1:MovieClip;
      
      public var equip2:MovieClip;
      
      public var equip3:MovieClip;
      
      public var btn_acc:SimpleButton;
      
      public var hero:MovieClip;
      
      public var equip4:MovieClip;
      
      public var btn_skill:SimpleButton;
      
      public var equip5:MovieClip;
      
      public var btn_prev:SimpleButton;
      
      public var equip6:MovieClip;
      
      public var slot1:MovieClip;
      
      public var slot2:MovieClip;
      
      public var slot3:MovieClip;
      
      public var slot10:MovieClip;
      
      public var slot4:MovieClip;
      
      public var slot11:MovieClip;
      
      public var btn_next:SimpleButton;
      
      public var slot5:MovieClip;
      
      public var slot12:MovieClip;
      
      public var slot6:MovieClip;
      
      public var page:TextField;
      
      public var slot7:MovieClip;
      
      public var btn_equip:SimpleButton;
      
      public var btn_help:SimpleButton;
      
      public var slot8:MovieClip;
      
      public var slot9:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var pageNum:int = 1;
      
      private var selectEquipNum:int = 0;
      
      private var selectSlotNum:int = 0;
      
      private var selectEquipID:int = 0;
      
      private var selectSlotID:int = 0;
      
      public function WorldMapFormation()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         var _loc2_:* = undefined;
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_close.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.btn_help.addEventListener(MouseEvent.CLICK,this.helpClick,false,0,true);
         this.btn_acc.addEventListener(MouseEvent.CLICK,this.accClick,false,0,true);
         this.btn_skill.addEventListener(MouseEvent.CLICK,this.skillClick,false,0,true);
         this.btn_equip.addEventListener(MouseEvent.CLICK,this.equipClick,false,0,true);
         this.btn_remove.addEventListener(MouseEvent.CLICK,this.removeClick,false,0,true);
         this.btn_prev.addEventListener(MouseEvent.CLICK,this.prevClick,false,0,true);
         this.btn_next.addEventListener(MouseEvent.CLICK,this.nextClick,false,0,true);
         this.hero.addEventListener(MouseEvent.CLICK,this.heroClick,false,0,true);
         this.equip1.addEventListener(MouseEvent.CLICK,this.equip1Click,false,0,true);
         this.equip2.addEventListener(MouseEvent.CLICK,this.equip2Click,false,0,true);
         this.equip3.addEventListener(MouseEvent.CLICK,this.equip3Click,false,0,true);
         this.equip4.addEventListener(MouseEvent.CLICK,this.equip4Click,false,0,true);
         this.equip5.addEventListener(MouseEvent.CLICK,this.equip5Click,false,0,true);
         this.equip6.addEventListener(MouseEvent.CLICK,this.equip6Click,false,0,true);
         this.slot1.addEventListener(MouseEvent.CLICK,this.slot1Click,false,0,true);
         this.slot2.addEventListener(MouseEvent.CLICK,this.slot2Click,false,0,true);
         this.slot3.addEventListener(MouseEvent.CLICK,this.slot3Click,false,0,true);
         this.slot4.addEventListener(MouseEvent.CLICK,this.slot4Click,false,0,true);
         this.slot5.addEventListener(MouseEvent.CLICK,this.slot5Click,false,0,true);
         this.slot6.addEventListener(MouseEvent.CLICK,this.slot6Click,false,0,true);
         this.slot7.addEventListener(MouseEvent.CLICK,this.slot7Click,false,0,true);
         this.slot8.addEventListener(MouseEvent.CLICK,this.slot8Click,false,0,true);
         this.slot9.addEventListener(MouseEvent.CLICK,this.slot9Click,false,0,true);
         this.slot10.addEventListener(MouseEvent.CLICK,this.slot10Click,false,0,true);
         this.slot11.addEventListener(MouseEvent.CLICK,this.slot11Click,false,0,true);
         this.slot12.addEventListener(MouseEvent.CLICK,this.slot12Click,false,0,true);
         this.pageNum = 1;
         this.updateView();
         trace("init formation ... ok !");
         if(this.mGF.datMgr.hero_select_id == 1)
         {
            this.mGF.soundMgr.playBgmHeroTheme1();
         }
         else if(this.mGF.datMgr.hero_select_id == 2)
         {
            this.mGF.soundMgr.playBgmHeroTheme2();
         }
         else
         {
            this.mGF.soundMgr.playBgmHeroTheme3();
         }
         if(this.mGF.datMgr.help_formation == 0)
         {
            _loc2_ = new worldmap_formation_help_mc();
            _loc2_.init(this.mGF);
            this.mGF.datMgr.help_formation = 1;
         }
      }
      
      public function destroy() : *
      {
         this.mGF.achievementCheck();
         this.mGF.requestSave();
         this.mGF.soundMgr.playBgmWorld();
         this.btn_close.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.btn_help.removeEventListener(MouseEvent.CLICK,this.helpClick);
         this.btn_acc.removeEventListener(MouseEvent.CLICK,this.accClick);
         this.btn_skill.removeEventListener(MouseEvent.CLICK,this.skillClick);
         this.btn_equip.removeEventListener(MouseEvent.CLICK,this.equipClick);
         this.btn_remove.removeEventListener(MouseEvent.CLICK,this.removeClick);
         this.btn_prev.removeEventListener(MouseEvent.CLICK,this.prevClick);
         this.btn_next.removeEventListener(MouseEvent.CLICK,this.nextClick);
         this.hero.removeEventListener(MouseEvent.CLICK,this.heroClick);
         this.equip1.removeEventListener(MouseEvent.CLICK,this.equip1Click);
         this.equip2.removeEventListener(MouseEvent.CLICK,this.equip2Click);
         this.equip3.removeEventListener(MouseEvent.CLICK,this.equip3Click);
         this.equip4.removeEventListener(MouseEvent.CLICK,this.equip4Click);
         this.equip5.removeEventListener(MouseEvent.CLICK,this.equip5Click);
         this.equip6.removeEventListener(MouseEvent.CLICK,this.equip6Click);
         this.slot1.removeEventListener(MouseEvent.CLICK,this.slot1Click);
         this.slot2.removeEventListener(MouseEvent.CLICK,this.slot2Click);
         this.slot3.removeEventListener(MouseEvent.CLICK,this.slot3Click);
         this.slot4.removeEventListener(MouseEvent.CLICK,this.slot4Click);
         this.slot5.removeEventListener(MouseEvent.CLICK,this.slot5Click);
         this.slot6.removeEventListener(MouseEvent.CLICK,this.slot6Click);
         this.slot7.removeEventListener(MouseEvent.CLICK,this.slot7Click);
         this.slot8.removeEventListener(MouseEvent.CLICK,this.slot8Click);
         this.slot9.removeEventListener(MouseEvent.CLICK,this.slot9Click);
         this.slot10.removeEventListener(MouseEvent.CLICK,this.slot10Click);
         this.slot11.removeEventListener(MouseEvent.CLICK,this.slot11Click);
         this.slot12.removeEventListener(MouseEvent.CLICK,this.slot12Click);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy formation ... ok !");
      }
      
      public function updateView() : *
      {
         this.unitEquipParsing(this.hero,this.mGF.datMgr.hero_select_id,this.selectEquipNum,99);
         this.unitEquipParsing(this.equip1,this.mGF.datMgr.unit_equip1_id,this.selectEquipNum,1);
         this.unitEquipParsing(this.equip2,this.mGF.datMgr.unit_equip2_id,this.selectEquipNum,2);
         this.unitEquipParsing(this.equip3,this.mGF.datMgr.unit_equip3_id,this.selectEquipNum,3);
         this.unitEquipParsing(this.equip4,this.mGF.datMgr.unit_equip4_id,this.selectEquipNum,4);
         this.unitEquipParsing(this.equip5,this.mGF.datMgr.unit_equip5_id,this.selectEquipNum,5);
         this.unitEquipParsing(this.equip6,this.mGF.datMgr.unit_equip6_id,this.selectEquipNum,6);
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         var _loc3_:int = 0;
         var _loc4_:int = 0;
         var _loc5_:int = 0;
         var _loc6_:int = 0;
         var _loc7_:int = 0;
         var _loc8_:int = 0;
         var _loc9_:int = 0;
         var _loc10_:int = 0;
         var _loc11_:int = 0;
         var _loc12_:int = 0;
         if(this.pageNum == 1)
         {
            _loc1_ = 10;
            _loc2_ = 11;
            _loc3_ = 12;
            _loc4_ = 13;
            _loc5_ = 14;
            _loc6_ = 15;
            _loc7_ = 16;
            _loc8_ = 17;
            _loc9_ = 18;
            _loc10_ = 19;
            _loc11_ = 20;
            _loc12_ = 21;
         }
         else if(this.pageNum == 2)
         {
            _loc1_ = 22;
            _loc2_ = 23;
            _loc3_ = 24;
            _loc4_ = 25;
            _loc5_ = 26;
            _loc6_ = 27;
            _loc7_ = 28;
            _loc8_ = 0;
            _loc9_ = 0;
            _loc10_ = 0;
            _loc11_ = 0;
            _loc12_ = 0;
         }
         else if(this.pageNum == 3)
         {
            _loc1_ = 50;
            _loc2_ = 51;
            _loc3_ = 52;
            _loc4_ = 53;
            _loc5_ = 54;
            _loc6_ = 55;
            _loc7_ = 56;
            _loc8_ = 57;
            _loc9_ = 58;
            _loc10_ = 59;
            _loc11_ = 60;
            _loc12_ = 0;
         }
         this.unitSlotParsing(this.slot1,_loc1_,this.mGF.datMgr.unitGetValue(_loc1_,"stat"),this.selectSlotNum,1);
         this.unitSlotParsing(this.slot2,_loc2_,this.mGF.datMgr.unitGetValue(_loc2_,"stat"),this.selectSlotNum,2);
         this.unitSlotParsing(this.slot3,_loc3_,this.mGF.datMgr.unitGetValue(_loc3_,"stat"),this.selectSlotNum,3);
         this.unitSlotParsing(this.slot4,_loc4_,this.mGF.datMgr.unitGetValue(_loc4_,"stat"),this.selectSlotNum,4);
         this.unitSlotParsing(this.slot5,_loc5_,this.mGF.datMgr.unitGetValue(_loc5_,"stat"),this.selectSlotNum,5);
         this.unitSlotParsing(this.slot6,_loc6_,this.mGF.datMgr.unitGetValue(_loc6_,"stat"),this.selectSlotNum,6);
         this.unitSlotParsing(this.slot7,_loc7_,this.mGF.datMgr.unitGetValue(_loc7_,"stat"),this.selectSlotNum,7);
         this.unitSlotParsing(this.slot8,_loc8_,this.mGF.datMgr.unitGetValue(_loc8_,"stat"),this.selectSlotNum,8);
         this.unitSlotParsing(this.slot9,_loc9_,this.mGF.datMgr.unitGetValue(_loc9_,"stat"),this.selectSlotNum,9);
         this.unitSlotParsing(this.slot10,_loc10_,this.mGF.datMgr.unitGetValue(_loc10_,"stat"),this.selectSlotNum,10);
         this.unitSlotParsing(this.slot11,_loc11_,this.mGF.datMgr.unitGetValue(_loc11_,"stat"),this.selectSlotNum,11);
         this.unitSlotParsing(this.slot12,_loc12_,this.mGF.datMgr.unitGetValue(_loc12_,"stat"),this.selectSlotNum,12);
         this.page.htmlText = String("Page " + this.pageNum + " / " + "3");
         this.btn_acc.visible = false;
         this.btn_skill.visible = false;
         this.btn_equip.visible = false;
         this.btn_remove.visible = false;
         if(this.selectEquipNum == 99)
         {
            this.btn_acc.visible = true;
            this.btn_skill.visible = true;
         }
         else if(this.selectEquipNum > 0)
         {
            this.btn_acc.visible = true;
            this.btn_skill.visible = true;
            this.btn_remove.visible = true;
         }
         else if(this.selectSlotNum > 0)
         {
            this.btn_acc.visible = true;
            this.btn_skill.visible = true;
            this.btn_equip.visible = true;
         }
      }
      
      private function unitEquipParsing(param1:*, param2:int = 0, param3:int = 0, param4:int = 0) : *
      {
         param1.buttonMode = false;
         param1.icon.visible = false;
         param1.select.visible = false;
         param1.item.visible = false;
         if(param2 > 0)
         {
            param1.buttonMode = true;
            param1.icon.visible = true;
            param1.icon.gotoAndStop(param2);
            if(param3 > 0)
            {
               if(param3 == param4)
               {
                  param1.select.visible = true;
               }
            }
            if(this.mGF.datMgr.unitGetValue(param2,"item") > 0)
            {
               param1.item.visible = true;
            }
         }
         param1.learn.visible = false;
         if(this.testSurplusExp(param2))
         {
            param1.learn.visible = true;
         }
      }
      
      private function unitSlotParsing(param1:*, param2:int = 0, param3:int = 0, param4:int = 0, param5:int = 0) : *
      {
         param1.buttonMode = false;
         param1.icon.visible = false;
         param1.icon.alpha = 1;
         param1.select.visible = false;
         param1.item.visible = false;
         param1.item.alpha = 1;
         if(param2 > 0)
         {
            param1.buttonMode = true;
            param1.icon.visible = true;
            param1.icon.gotoAndStop(param2);
            if(param4 > 0)
            {
               if(param4 == param5)
               {
                  param1.select.visible = true;
               }
            }
            if(param3 <= 0)
            {
               param1.icon.alpha = 0;
               param1.item.alpha = 0;
            }
            if(param3 == 1)
            {
               param1.icon.alpha = 1;
               param1.item.alpha = 1;
            }
            if(param3 == 2)
            {
               param1.icon.alpha = 0.5;
               param1.item.alpha = 0.5;
            }
            if(this.mGF.datMgr.unitGetValue(param2,"item") > 0)
            {
               param1.item.visible = true;
            }
         }
         param1.learn.visible = false;
         if(this.testSurplusExp(param2))
         {
            param1.learn.visible = true;
         }
      }
      
      private function testSurplusExp(param1:int = 0) : Boolean
      {
         var _loc2_:int = param1;
         var _loc3_:* = new CharBaseStat(_loc2_);
         var _loc4_:int = int(this.mGF.datMgr.unitGetValue(_loc2_,"exp"));
         var _loc5_:String = "null";
         var _loc6_:String = "null";
         var _loc7_:String = "null";
         var _loc8_:String = "null";
         var _loc9_:String = "null";
         var _loc10_:String = "null";
         var _loc11_:String = "null";
         var _loc12_:String = "null";
         var _loc13_:String = "null";
         var _loc14_:* = new CharAbilityStat();
         if(_loc2_ > 0)
         {
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability1") > 0)
            {
               _loc5_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability2") > 0)
            {
               _loc6_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability3") > 0)
            {
               _loc7_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability4") > 0)
            {
               _loc8_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability5") > 0)
            {
               _loc9_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability6") > 0)
            {
               _loc10_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability7") > 0)
            {
               _loc11_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability8") > 0)
            {
               _loc12_ = "";
            }
            if(this.mGF.datMgr.unitGetValue(_loc2_,"ability9") > 0)
            {
               _loc13_ = "";
            }
            if(_loc5_ != "")
            {
               _loc5_ = _loc3_.ability_name_id_1;
            }
            if(_loc6_ != "")
            {
               _loc6_ = _loc3_.ability_name_id_2;
            }
            if(_loc7_ != "")
            {
               _loc7_ = _loc3_.ability_name_id_3;
            }
            if(_loc8_ != "")
            {
               _loc8_ = _loc3_.ability_name_id_4;
            }
            if(_loc9_ != "")
            {
               _loc9_ = _loc3_.ability_name_id_5;
            }
            if(_loc10_ != "")
            {
               _loc10_ = _loc3_.ability_name_id_6;
            }
            if(_loc11_ != "")
            {
               _loc11_ = _loc3_.ability_name_id_7;
            }
            if(_loc12_ != "")
            {
               _loc12_ = _loc3_.ability_name_id_8;
            }
            if(_loc13_ != "")
            {
               _loc13_ = _loc3_.ability_name_id_9;
            }
            if(_loc7_ != "" && _loc6_ != "")
            {
               _loc7_ = "";
            }
            if(_loc6_ != "" && _loc5_ != "")
            {
               _loc6_ = "";
            }
            if(_loc10_ != "" && _loc9_ != "")
            {
               _loc10_ = "";
            }
            if(_loc9_ != "" && _loc8_ != "")
            {
               _loc9_ = "";
            }
            if(_loc13_ != "" && _loc12_ != "")
            {
               _loc13_ = "";
            }
            if(_loc12_ != "" && _loc11_ != "")
            {
               _loc12_ = "";
            }
            trace("exp=" + _loc4_ + "+" + _loc5_ + "-" + _loc6_ + "-" + _loc7_ + "-" + _loc8_ + "-" + _loc9_ + "-" + _loc10_ + "-" + _loc11_ + "-" + _loc12_ + "-" + _loc13_);
            if(_loc5_ != "")
            {
               _loc14_.initNameID(_loc5_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc6_ != "")
            {
               _loc14_.initNameID(_loc6_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc7_ != "")
            {
               _loc14_.initNameID(_loc7_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc8_ != "")
            {
               _loc14_.initNameID(_loc8_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc9_ != "")
            {
               _loc14_.initNameID(_loc9_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc10_ != "")
            {
               _loc14_.initNameID(_loc10_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc11_ != "")
            {
               _loc14_.initNameID(_loc11_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc12_ != "")
            {
               _loc14_.initNameID(_loc12_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
            if(_loc13_ != "")
            {
               _loc14_.initNameID(_loc13_);
               if(_loc4_ >= _loc14_.rank * 15)
               {
                  return true;
               }
            }
         }
         return false;
      }
      
      private function selectEQUIP(param1:*, param2:int = 0) : *
      {
         this.selectEquipNum = 0;
         this.selectEquipID = 0;
         var _loc3_:int = 0;
         if(param2 == 1)
         {
            _loc3_ = int(this.mGF.datMgr.unit_equip1_id);
         }
         else if(param2 == 2)
         {
            _loc3_ = int(this.mGF.datMgr.unit_equip2_id);
         }
         else if(param2 == 3)
         {
            _loc3_ = int(this.mGF.datMgr.unit_equip3_id);
         }
         else if(param2 == 4)
         {
            _loc3_ = int(this.mGF.datMgr.unit_equip4_id);
         }
         else if(param2 == 5)
         {
            _loc3_ = int(this.mGF.datMgr.unit_equip5_id);
         }
         else if(param2 == 6)
         {
            _loc3_ = int(this.mGF.datMgr.unit_equip6_id);
         }
         else if(param2 == 99)
         {
            _loc3_ = int(this.mGF.datMgr.hero_select_id);
         }
         if(_loc3_ > 0)
         {
            this.selectEquipNum = param2;
            this.selectEquipID = _loc3_;
            this.selectSlotNum = 0;
            this.selectSlotID = 0;
         }
         this.updateView();
         trace("equip ID = " + this.selectEquipID);
      }
      
      public function selectSLOT(param1:*, param2:int = 0) : *
      {
         this.selectSlotNum = 0;
         var _loc3_:int = int(param1.icon.currentFrame);
         if(this.mGF.datMgr.unitGetValue(_loc3_,"stat") == 1)
         {
            this.selectSlotNum = param2;
            this.selectSlotID = _loc3_;
            this.selectEquipNum = 0;
            this.selectEquipID = 0;
         }
         this.updateView();
      }
      
      public function getUnitSelected() : int
      {
         return Math.max(this.selectEquipID,this.selectSlotID);
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.destroy();
      }
      
      private function helpClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_help_mc();
         _loc2_.init(this.mGF);
      }
      
      private function prevClick(param1:MouseEvent) : void
      {
         --this.pageNum;
         if(this.pageNum < 1)
         {
            this.pageNum = 3;
         }
         this.selectSlotNum = 0;
         this.selectSlotID = 0;
         this.selectEquipNum = 0;
         this.selectEquipID = 0;
         this.updateView();
      }
      
      private function nextClick(param1:MouseEvent) : void
      {
         this.pageNum += 1;
         if(this.pageNum > 3)
         {
            this.pageNum = 1;
         }
         this.selectSlotNum = 0;
         this.selectSlotID = 0;
         this.selectEquipNum = 0;
         this.selectEquipID = 0;
         this.updateView();
      }
      
      private function accClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_acc_mc();
         _loc2_.init(this.mGF,this);
      }
      
      private function skillClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_skill_mc();
         _loc2_.init(this.mGF,this);
      }
      
      private function equipClick(param1:MouseEvent) : void
      {
         if(this.selectSlotNum > 0)
         {
            if(this.mGF.datMgr.unit_equip1_id == 0)
            {
               this.mGF.datMgr.unit_equip1_id = this.selectSlotID;
               this.mGF.datMgr.unitSetValue(this.selectSlotID,"stat",2);
               this.selectSlotNum = 0;
               this.selectSlotID = 0;
            }
            else if(this.mGF.datMgr.unit_equip2_id == 0)
            {
               this.mGF.datMgr.unit_equip2_id = this.selectSlotID;
               this.mGF.datMgr.unitSetValue(this.selectSlotID,"stat",2);
               this.selectSlotNum = 0;
               this.selectSlotID = 0;
            }
            else if(this.mGF.datMgr.unit_equip3_id == 0)
            {
               this.mGF.datMgr.unit_equip3_id = this.selectSlotID;
               this.mGF.datMgr.unitSetValue(this.selectSlotID,"stat",2);
               this.selectSlotNum = 0;
               this.selectSlotID = 0;
            }
            else if(this.mGF.datMgr.unit_equip4_id == 0)
            {
               this.mGF.datMgr.unit_equip4_id = this.selectSlotID;
               this.mGF.datMgr.unitSetValue(this.selectSlotID,"stat",2);
               this.selectSlotNum = 0;
               this.selectSlotID = 0;
            }
            else if(this.mGF.datMgr.unit_equip5_id == 0)
            {
               this.mGF.datMgr.unit_equip5_id = this.selectSlotID;
               this.mGF.datMgr.unitSetValue(this.selectSlotID,"stat",2);
               this.selectSlotNum = 0;
               this.selectSlotID = 0;
            }
            else if(this.mGF.datMgr.unit_equip6_id == 0)
            {
               this.mGF.datMgr.unit_equip6_id = this.selectSlotID;
               this.mGF.datMgr.unitSetValue(this.selectSlotID,"stat",2);
               this.selectSlotNum = 0;
               this.selectSlotID = 0;
            }
            else
            {
               this.mGF.utilMgr.messagePop("no equip slot available !");
            }
         }
         this.updateView();
      }
      
      private function removeClick(param1:MouseEvent) : void
      {
         if(this.selectEquipID > 0)
         {
            if(this.selectEquipNum == 1)
            {
               this.mGF.datMgr.unit_equip1_id = 0;
               this.mGF.datMgr.unitSetValue(this.selectEquipID,"stat",1);
               this.selectEquipNum = 0;
               this.selectEquipID = 0;
            }
            else if(this.selectEquipNum == 2)
            {
               this.mGF.datMgr.unit_equip2_id = 0;
               this.mGF.datMgr.unitSetValue(this.selectEquipID,"stat",1);
               this.selectEquipNum = 0;
               this.selectEquipID = 0;
            }
            else if(this.selectEquipNum == 3)
            {
               this.mGF.datMgr.unit_equip3_id = 0;
               this.mGF.datMgr.unitSetValue(this.selectEquipID,"stat",1);
               this.selectEquipNum = 0;
               this.selectEquipID = 0;
            }
            else if(this.selectEquipNum == 4)
            {
               this.mGF.datMgr.unit_equip4_id = 0;
               this.mGF.datMgr.unitSetValue(this.selectEquipID,"stat",1);
               this.selectEquipNum = 0;
               this.selectEquipID = 0;
            }
            else if(this.selectEquipNum == 5)
            {
               this.mGF.datMgr.unit_equip5_id = 0;
               this.mGF.datMgr.unitSetValue(this.selectEquipID,"stat",1);
               this.selectEquipNum = 0;
               this.selectEquipID = 0;
            }
            else if(this.selectEquipNum == 6)
            {
               this.mGF.datMgr.unit_equip6_id = 0;
               this.mGF.datMgr.unitSetValue(this.selectEquipID,"stat",1);
               this.selectEquipNum = 0;
               this.selectEquipID = 0;
            }
         }
         else
         {
            this.mGF.utilMgr.messagePop("empty slot !");
         }
         this.updateView();
      }
      
      private function heroClick(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.hero,99);
      }
      
      private function equip1Click(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.equip1,1);
      }
      
      private function equip2Click(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.equip2,2);
      }
      
      private function equip3Click(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.equip3,3);
      }
      
      private function equip4Click(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.equip4,4);
      }
      
      private function equip5Click(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.equip5,5);
      }
      
      private function equip6Click(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.equip6,6);
      }
      
      private function slot1Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot1,1);
      }
      
      private function slot2Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot2,2);
      }
      
      private function slot3Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot3,3);
      }
      
      private function slot4Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot4,4);
      }
      
      private function slot5Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot5,5);
      }
      
      private function slot6Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot6,6);
      }
      
      private function slot7Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot7,7);
      }
      
      private function slot8Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot8,8);
      }
      
      private function slot9Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot9,9);
      }
      
      private function slot10Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot10,10);
      }
      
      private function slot11Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot11,11);
      }
      
      private function slot12Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot12,12);
      }
   }
}

