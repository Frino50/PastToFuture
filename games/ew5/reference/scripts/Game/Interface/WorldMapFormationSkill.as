package Game.Interface
{
   import Game.System.StatDef.*;
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   import flash.text.TextField;
   
   public class WorldMapFormationSkill extends MovieClip
   {
      
      public var skill5:MovieClip;
      
      public var btn_close:SimpleButton;
      
      public var skill6:MovieClip;
      
      public var unit_atktype:TextField;
      
      public var unit_strike:TextField;
      
      public var unit:MovieClip;
      
      public var skill7:MovieClip;
      
      public var unit_spd:TextField;
      
      public var skill8:MovieClip;
      
      public var unit_magic:TextField;
      
      public var skill9:MovieClip;
      
      public var btn_learn:SimpleButton;
      
      public var unit_name:TextField;
      
      public var unit_pierce:TextField;
      
      public var unit_hp:TextField;
      
      public var skill1:MovieClip;
      
      public var skill2:MovieClip;
      
      public var info:TextField;
      
      public var skill3:MovieClip;
      
      public var exp:TextField;
      
      public var skill4:MovieClip;
      
      public var unit_atk:TextField;
      
      public var unit_slash:TextField;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var clipForm:*;
      
      private var selectSlotID:int = 0;
      
      private var selectSlotNum:int = 0;
      
      private var unitID:int = 0;
      
      private var skillID1:int = 0;
      
      private var skillID2:int = 0;
      
      private var skillID3:int = 0;
      
      private var skillID4:int = 0;
      
      private var skillID5:int = 0;
      
      private var skillID6:int = 0;
      
      private var skillID7:int = 0;
      
      private var skillID8:int = 0;
      
      private var skillID9:int = 0;
      
      public function WorldMapFormationSkill()
      {
         super();
      }
      
      public function init(param1:*, param2:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.clipForm = param2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_close.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.btn_learn.addEventListener(MouseEvent.CLICK,this.learnClick,false,0,true);
         this.skill1.addEventListener(MouseEvent.CLICK,this.skill1Click,false,0,true);
         this.skill2.addEventListener(MouseEvent.CLICK,this.skill2Click,false,0,true);
         this.skill3.addEventListener(MouseEvent.CLICK,this.skill3Click,false,0,true);
         this.skill4.addEventListener(MouseEvent.CLICK,this.skill4Click,false,0,true);
         this.skill5.addEventListener(MouseEvent.CLICK,this.skill5Click,false,0,true);
         this.skill6.addEventListener(MouseEvent.CLICK,this.skill6Click,false,0,true);
         this.skill7.addEventListener(MouseEvent.CLICK,this.skill7Click,false,0,true);
         this.skill8.addEventListener(MouseEvent.CLICK,this.skill8Click,false,0,true);
         this.skill9.addEventListener(MouseEvent.CLICK,this.skill9Click,false,0,true);
         this.unitID = this.clipForm.getUnitSelected();
         this.updateView();
         trace("init formation skill ... ok !");
      }
      
      public function destroy() : *
      {
         this.btn_close.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.btn_learn.removeEventListener(MouseEvent.CLICK,this.learnClick);
         this.skill1.removeEventListener(MouseEvent.CLICK,this.skill1Click);
         this.skill2.removeEventListener(MouseEvent.CLICK,this.skill2Click);
         this.skill3.removeEventListener(MouseEvent.CLICK,this.skill3Click);
         this.skill4.removeEventListener(MouseEvent.CLICK,this.skill4Click);
         this.skill5.removeEventListener(MouseEvent.CLICK,this.skill5Click);
         this.skill6.removeEventListener(MouseEvent.CLICK,this.skill6Click);
         this.skill7.removeEventListener(MouseEvent.CLICK,this.skill7Click);
         this.skill8.removeEventListener(MouseEvent.CLICK,this.skill8Click);
         this.skill9.removeEventListener(MouseEvent.CLICK,this.skill9Click);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         this.clipForm = null;
         trace("destroy formation skill ... ok !");
      }
      
      private function updateView() : *
      {
         var _loc3_:* = undefined;
         this.unit.icon.gotoAndStop(this.unitID);
         this.unit.select.visible = false;
         this.unit.item.visible = false;
         this.unit.learn.visible = false;
         this.info.htmlText = String("");
         if(this.selectSlotNum > 0)
         {
            _loc3_ = new CharAbilityStat(this.selectSlotID);
            this.info.htmlText = String("[" + _loc3_.name_str + "] " + _loc3_.desc);
            if(_loc3_.isSpellType())
            {
               this.info.htmlText = String("[" + _loc3_.name_str + "] " + _loc3_.desc + " (cost:" + _loc3_.spell_manacost + "mp)");
            }
         }
         this.skillSlotParsing(this.skill1,this.selectSlotNum,1);
         this.skillSlotParsing(this.skill2,this.selectSlotNum,2);
         this.skillSlotParsing(this.skill3,this.selectSlotNum,3);
         this.skillSlotParsing(this.skill4,this.selectSlotNum,4);
         this.skillSlotParsing(this.skill5,this.selectSlotNum,5);
         this.skillSlotParsing(this.skill6,this.selectSlotNum,6);
         this.skillSlotParsing(this.skill7,this.selectSlotNum,7);
         this.skillSlotParsing(this.skill8,this.selectSlotNum,8);
         this.skillSlotParsing(this.skill9,this.selectSlotNum,9);
         var _loc1_:* = new CharTotalStat(this.unitID);
         _loc1_.unlockAbilityPlayer(this.mGF.datMgr);
         this.unit_name.htmlText = String(_loc1_.name_str);
         this.unit_hp.htmlText = String(_loc1_.health);
         this.unit_atk.htmlText = String(_loc1_.attack);
         this.unit_atktype.htmlText = String(_loc1_.attack_type);
         this.unit_spd.htmlText = String(_loc1_.pop);
         this.unit_strike.htmlText = String(_loc1_.getResistanceStr(_loc1_.resist_strike));
         this.unit_slash.htmlText = String(_loc1_.getResistanceStr(_loc1_.resist_slash));
         this.unit_pierce.htmlText = String(_loc1_.getResistanceStr(_loc1_.resist_pierce));
         this.unit_magic.htmlText = String(_loc1_.getResistanceStr(_loc1_.resist_magic));
         this.exp.htmlText = String(this.mGF.datMgr.unitGetValue(this.unitID,"exp") + " exp");
         var _loc2_:int = 0;
         if(this.selectSlotNum == 1)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability1"));
         }
         else if(this.selectSlotNum == 2)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability2"));
         }
         else if(this.selectSlotNum == 3)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability3"));
         }
         else if(this.selectSlotNum == 4)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability4"));
         }
         else if(this.selectSlotNum == 5)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability5"));
         }
         else if(this.selectSlotNum == 6)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability6"));
         }
         else if(this.selectSlotNum == 7)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability7"));
         }
         else if(this.selectSlotNum == 8)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability8"));
         }
         else if(this.selectSlotNum == 9)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability9"));
         }
         if(this.selectSlotNum > 0 && _loc2_ == 0)
         {
            this.btn_learn.visible = true;
         }
         else
         {
            this.btn_learn.visible = false;
         }
      }
      
      private function skillSlotParsing(param1:*, param2:int = 0, param3:int = 0) : *
      {
         param1.icon.visible = false;
         param1.select.visible = false;
         param1.icon.alpha = 1;
         param1.cost.htmlText = String("");
         param1.buttonMode = false;
         var _loc4_:* = new CharTotalStat(this.unitID);
         _loc4_.unlockAbility();
         var _loc5_:int = 0;
         var _loc6_:int = 0;
         var _loc7_:int = 0;
         if(param3 == 1)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability1"));
            _loc6_ = 999;
            _loc7_ = int(_loc4_.unit_ability1_id);
         }
         else if(param3 == 2)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability2"));
            _loc6_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability1"));
            _loc7_ = int(_loc4_.unit_ability2_id);
         }
         else if(param3 == 3)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability3"));
            _loc6_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability2"));
            _loc7_ = int(_loc4_.unit_ability3_id);
         }
         else if(param3 == 4)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability4"));
            _loc6_ = 999;
            _loc7_ = int(_loc4_.unit_ability4_id);
         }
         else if(param3 == 5)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability5"));
            _loc6_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability4"));
            _loc7_ = int(_loc4_.unit_ability5_id);
         }
         else if(param3 == 6)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability6"));
            _loc6_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability5"));
            _loc7_ = int(_loc4_.unit_ability6_id);
         }
         else if(param3 == 7)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability7"));
            _loc6_ = 999;
            _loc7_ = int(_loc4_.unit_ability7_id);
         }
         else if(param3 == 8)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability8"));
            _loc6_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability7"));
            _loc7_ = int(_loc4_.unit_ability8_id);
         }
         else if(param3 == 9)
         {
            _loc5_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability9"));
            _loc6_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"ability8"));
            _loc7_ = int(_loc4_.unit_ability9_id);
         }
         var _loc8_:* = new CharAbilityStat(_loc7_);
         if(_loc5_ > 0)
         {
            param1.icon.gotoAndStop(_loc7_);
            param1.cost.htmlText = String("MAX");
            param1.icon.visible = true;
            param1.buttonMode = true;
            if(param2 > 0)
            {
               if(param2 == param3)
               {
                  param1.select.visible = true;
               }
            }
         }
         else if(_loc6_ > 0)
         {
            param1.icon.gotoAndStop(_loc7_);
            param1.cost.htmlText = String(_loc8_.rank * 15);
            param1.icon.visible = true;
            param1.icon.alpha = 0.5;
            param1.buttonMode = true;
            if(param2 > 0)
            {
               if(param2 == param3)
               {
                  param1.select.visible = true;
               }
            }
         }
      }
      
      public function selectSLOT(param1:*, param2:int = 0) : *
      {
         this.selectSlotNum = 0;
         this.selectSlotID = 0;
         if(param1.icon.visible)
         {
            this.selectSlotNum = param2;
            this.selectSlotID = param1.icon.currentFrame;
         }
         this.updateView();
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.clipForm.updateView();
         this.destroy();
      }
      
      private function learnClick(param1:MouseEvent) : void
      {
         var _loc2_:int = 0;
         var _loc3_:int = 0;
         var _loc4_:* = undefined;
         if(this.selectSlotNum > 0)
         {
            _loc2_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"exp"));
            _loc3_ = 0;
            _loc4_ = new CharAbilityStat(this.selectSlotID);
            _loc3_ = _loc4_.rank * 15;
            if(_loc2_ >= _loc3_)
            {
               if(this.selectSlotNum == 1)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability1",this.selectSlotID);
               }
               else if(this.selectSlotNum == 2)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability2",this.selectSlotID);
               }
               else if(this.selectSlotNum == 3)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability3",this.selectSlotID);
               }
               else if(this.selectSlotNum == 4)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability4",this.selectSlotID);
               }
               else if(this.selectSlotNum == 5)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability5",this.selectSlotID);
               }
               else if(this.selectSlotNum == 6)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability6",this.selectSlotID);
               }
               else if(this.selectSlotNum == 7)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability7",this.selectSlotID);
               }
               else if(this.selectSlotNum == 8)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability8",this.selectSlotID);
               }
               else if(this.selectSlotNum == 9)
               {
                  this.mGF.datMgr.unitSetValue(this.unitID,"ability9",this.selectSlotID);
               }
               _loc2_ = Math.max(_loc2_ - _loc3_,0);
               this.mGF.datMgr.unitSetValue(this.unitID,"exp",_loc2_);
               this.selectSlotNum = 0;
               this.selectSlotID = 0;
            }
            else
            {
               this.mGF.utilMgr.messagePop("not enough exp!");
            }
            this.updateView();
         }
      }
      
      private function skill1Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill1,1);
      }
      
      private function skill2Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill2,2);
      }
      
      private function skill3Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill3,3);
      }
      
      private function skill4Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill4,4);
      }
      
      private function skill5Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill5,5);
      }
      
      private function skill6Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill6,6);
      }
      
      private function skill7Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill7,7);
      }
      
      private function skill8Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill8,8);
      }
      
      private function skill9Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.skill9,9);
      }
   }
}

